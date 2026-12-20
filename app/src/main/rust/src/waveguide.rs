//! Extended 1D Digital Waveguide guitar string synthesis.
//!
//! Models:
//! - Fractional delay line (3rd-order Lagrange interpolation) for continuous pitch bends & slides
//! - Cascaded 1st-order allpass dispersion filters for string stiffness (inharmonicity B)
//! - Frequency-dependent loss filter with dynamic palm-mute damping
//! - Excitation shaping (Pick, Fingerstyle, Thumb, Slap) + pick position comb + scrape noise
//! - Legato (hammer-on / pull-off) energy preservation
//! - Natural & pinch harmonic nodal damping
//! - Nonlinear tension modulation & fret buzz/slap waveshaping
//! - Magnetic pole pull ("stratitis") subtle damping when pole distance is very small

use crate::params::{ArticulationMode, EngineParams, HarmonicMode};
use std::f32::consts::TAU;

const MAX_DELAY: usize = 4096;

/// Simple fast xorshift32 PRNG for pick noise & scrape transients (allocation-free).
#[derive(Clone, Copy)]
struct FastRng(u32);

impl FastRng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    #[inline]
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// First-order allpass filter: H(z) = (a + z^-1) / (1 + a*z^-1)
#[derive(Clone, Copy, Default)]
struct Allpass1 {
    z1: f32,
}

impl Allpass1 {
    #[inline]
    fn process(&mut self, x: f32, a: f32) -> f32 {
        let y = a * x + self.z1;
        self.z1 = x - a * y;
        y
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
    }
}

/// Single guitar string digital waveguide.
pub struct GuitarString {
    sample_rate: f32,
    delay_line: Vec<f32>,
    write_idx: usize,

    // Tuning & pitch tracking
    open_freq_hz: f32,
    current_fret: f32,
    target_fret: f32,
    bend_semitones: f32,
    vibrato_phase: f32,
    gauge_factor: f32, // Higher for thicker wound bass strings (0.6..1.8)

    // Loop filters
    disp1: Allpass1,
    disp2: Allpass1,
    loss_state: f32,
    nodal_state: f32,

    // Excitation / transient state
    noise_lp_state: f32,
    scrape_env: f32,
    harmonic_notch_gain: f32,
    energy_env: f32,
    is_active: bool,
    rng: FastRng,
}

impl GuitarString {
    pub fn new(sample_rate: f32, open_freq_hz: f32, gauge_factor: f32, seed: u32) -> Self {
        Self {
            sample_rate,
            delay_line: vec![0.0; MAX_DELAY],
            write_idx: 0,
            open_freq_hz,
            current_fret: 0.0,
            target_fret: 0.0,
            bend_semitones: 0.0,
            vibrato_phase: 0.0,
            gauge_factor,
            disp1: Allpass1::default(),
            disp2: Allpass1::default(),
            loss_state: 0.0,
            nodal_state: 0.0,
            noise_lp_state: 0.0,
            scrape_env: 0.0,
            harmonic_notch_gain: 0.0,
            energy_env: 0.0,
            is_active: false,
            rng: FastRng::new(seed),
        }
    }

    pub fn set_open_freq(&mut self, freq_hz: f32) {
        self.open_freq_hz = freq_hz.max(30.0);
    }

    pub fn set_fret(&mut self, fret: f32, slide: bool) {
        self.target_fret = fret.clamp(0.0, 24.0);
        if !slide {
            self.current_fret = self.target_fret;
        }
    }

    pub fn set_bend(&mut self, semitones: f32) {
        self.bend_semitones = semitones.clamp(-2.0, 4.0);
    }

    pub fn mute(&mut self) {
        for s in &mut self.delay_line {
            *s *= 0.02;
        }
        self.energy_env *= 0.05;
        self.scrape_env = 0.0;
    }

    /// Reads the waveguide at a fractional delay offset using 3rd-order Lagrange interpolation.
    #[inline]
    pub fn read_fractional(&self, delay_samples: f32) -> f32 {
        let d = delay_samples.clamp(2.0, (MAX_DELAY - 4) as f32);
        let d_int = d.floor() as usize;
        let frac = d - d_int as f32;

        let idx = |offset: usize| -> f32 {
            let p = (self.write_idx + MAX_DELAY - (d_int + offset) % MAX_DELAY) % MAX_DELAY;
            self.delay_line[p]
        };

        let y0 = idx(0);
        let y1 = idx(1);
        let y2 = idx(2);
        let y3 = idx(3);

        // 3rd-order Lagrange coefficients
        let fm1 = frac - 1.0;
        let fm2 = frac - 2.0;
        let fm3 = frac - 3.0;

        let c0 = -fm1 * fm2 * fm3 / 6.0;
        let c1 = frac * fm2 * fm3 / 2.0;
        let c2 = -frac * fm1 * fm3 / 2.0;
        let c3 = frac * fm1 * fm2 / 6.0;

        c0 * y0 + c1 * y1 + c2 * y2 + c3 * y3
    }

    /// Excite the string at `fret` with `velocity` (0.0..1.0).
    pub fn pluck(&mut self, fret: f32, velocity: f32, params: &EngineParams) {
        let vel = velocity.clamp(0.05, 1.0);
        let legato = params.legato_enabled && self.is_active && self.energy_env > 0.01;
        self.set_fret(fret, params.slide_mode);

        let f0 = self.effective_frequency(0.0);
        let delay_len = (self.sample_rate / f0).clamp(16.0, (MAX_DELAY - 8) as f32);
        let n_len = delay_len.round() as usize;

        let pick_pos = params.pick_position.clamp(0.05, 0.5);
        let comb_samples = (pick_pos * delay_len).max(1.0);

        // Excitation brightness based on articulation mode + pick hardness
        let (brightness, transient_gain, pulse_width) = match params.articulation {
            ArticulationMode::Pick => (0.25 + 0.72 * params.pick_hardness, 1.0, 0.06),
            ArticulationMode::Fingerstyle => (0.14 + 0.35 * params.pick_hardness, 0.78, 0.24),
            ArticulationMode::Thumb => (0.08 + 0.22 * params.pick_hardness, 0.85, 0.34),
            ArticulationMode::Slap => (0.55 + 0.42 * params.pick_hardness, 1.25, 0.04),
        };

        let inject_scale = if legato { 0.32 } else { 1.0 } * vel * transient_gain;

        // If harmonic mode is active, target harmonic frequency directly via nodal excitation
        let node_ratio = params.harmonic_mode.node_ratio();
        self.harmonic_notch_gain = if node_ratio.is_some() { 0.92 } else { 0.0 };

        // Generate one period of shaped excitation into the delay buffer
        let mut lp = 0.0_f32;
        let alpha = (0.05 + brightness * 0.9).clamp(0.05, 0.98);
        let scrape_mix = params.pick_angle_scrape * if legato { 0.1 } else { 0.45 };

        let mut buf = vec![0.0_f32; n_len];
        for i in 0..n_len {
            let phase = i as f32 / n_len as f32;
            // Base triangular-cosine displacement profile shaped by pick_pos & pulse_width
            let shape = if phase < pick_pos {
                phase / pick_pos
            } else {
                (1.0 - phase) / (1.0 - pick_pos)
            };
            // Soften edges based on flesh/pick pulse width
            let softened = shape.powf(0.65 + pulse_width * 2.5);

            // Broadband pluck noise filtered by pick hardness
            let raw_noise = self.rng.next_f32();
            lp += alpha * (raw_noise - lp);

            let exc = 0.62 * (softened * 2.0 - 1.0) + (0.38 + scrape_mix) * lp;
            buf[i] = exc;
        }

        // Apply pick-position comb filter: y[n] = x[n] - x[n - M]
        let comb_m = comb_samples.round() as usize;
        for i in 0..n_len {
            let delayed = if i >= comb_m {
                buf[i - comb_m]
            } else {
                buf[n_len + i - comb_m] * 0.5
            };
            let mut sample = (buf[i] - 0.85 * delayed) * inject_scale * 0.65;

            // Emphasize harmonic overtone node if active
            if let Some(node) = node_ratio {
                let harmonic_order = (1.0 / node).round();
                let h_wave = (TAU * harmonic_order * (i as f32 / n_len as f32)).sin();
                sample = sample * 0.35 + h_wave * inject_scale * 0.55;
            }

            let dst = (self.write_idx + MAX_DELAY - n_len + i) % MAX_DELAY;
            if legato {
                self.delay_line[dst] = (self.delay_line[dst] * 0.72 + sample).clamp(-1.8, 1.8);
            } else {
                self.delay_line[dst] = sample.clamp(-1.8, 1.8);
            }
        }

        if !legato {
            self.disp1.reset();
            self.disp2.reset();
            self.loss_state = 0.0;
            self.nodal_state = 0.0;
        }

        self.scrape_env = params.pick_angle_scrape * vel * if legato { 0.15 } else { 0.7 };
        self.energy_env = (self.energy_env * 0.3 + vel).clamp(0.0, 1.5);
        self.is_active = true;
    }

    #[inline]
    fn effective_frequency(&self, vibrato_cents: f32) -> f32 {
        let total_semitones = self.current_fret + self.bend_semitones + vibrato_cents / 100.0;
        self.open_freq_hz * 2.0_f32.powf(total_semitones / 12.0)
    }

    /// Advances the waveguide by one sample and returns the raw bridge-referenced displacement.
    /// Pickup physics uses `sample_displacement_at()` right after `tick()`.
    #[inline]
    pub fn tick(&mut self, params: &EngineParams) -> f32 {
        if !self.is_active {
            return 0.0;
        }

        // Smooth fret slide ramping
        if (self.target_fret - self.current_fret).abs() > 0.0005 {
            let glide = if params.slide_mode { 0.0018 } else { 0.08 };
            self.current_fret += (self.target_fret - self.current_fret) * glide;
        } else {
            self.current_fret = self.target_fret;
        }

        // Vibrato LFO
        let vib_cents = if params.vibrato_enabled {
            self.vibrato_phase += params.vibrato_rate_hz / self.sample_rate;
            if self.vibrato_phase >= 1.0 {
                self.vibrato_phase -= 1.0;
            }
            (self.vibrato_phase * TAU).sin() * params.vibrato_depth_cents
        } else {
            0.0
        };

        let f0 = self.effective_frequency(vib_cents);
        let base_delay = self.sample_rate / f0;

        // Nonlinear tension modulation: loud plucks raise string tension & pitch slightly
        let tension_mod = self.energy_env * self.energy_env * 0.85 * (1.0 / self.gauge_factor);
        // Dispersion delay compensation
        let disp_a = (params.stiffness_b * 0.28 * self.gauge_factor).clamp(0.0, 0.42);
        let disp_delay_comp = 2.0 * (1.0 - disp_a) / (1.0 + disp_a) - 1.0;
        let read_delay = (base_delay - tension_mod - disp_delay_comp.max(0.0))
            .clamp(4.0, (MAX_DELAY - 8) as f32);

        let mut x = self.read_fractional(read_delay);

        // Stiffness dispersion allpasses (creates stretched inharmonic partials)
        if disp_a > 0.001 {
            x = self.disp1.process(x, disp_a);
            x = self.disp2.process(x, disp_a * 0.82);
        }

        // Harmonic nodal comb damping (suppresses fundamental so natural/pinch harmonics ring)
        if let Some(node_ratio) = params.harmonic_mode.node_ratio() {
            let node_delay = (base_delay * node_ratio).clamp(2.0, (MAX_DELAY - 8) as f32);
            let node_sample = self.read_fractional(node_delay);
            let damped = x - self.harmonic_notch_gain * 0.35 * (x + node_sample);
            self.nodal_state = self.nodal_state * 0.9 + damped * 0.1;
            x = damped * 0.85 + self.nodal_state * 0.15;
        }

        // Frequency-dependent loss filter (1-pole lowpass)
        let pole_pull = ((3.0 - params.pole_distance_mm).max(0.0) / 3.0) * 0.15;
        let mute_extra = if params.palm_mute {
            params.palm_mute_amount * 0.55
        } else {
            0.0
        };
        let damping_p = (0.08 + params.string_damping * 0.38 + mute_extra + pole_pull).clamp(0.05, 0.92);

        // Compute loop gain from target T60 decay time
        let base_t60 = (4.8 / (0.65 + self.gauge_factor * 0.35)) * (1.0 - 0.72 * mute_extra);
        let t60 = (base_t60 * (1.15 - params.string_damping * 0.55) - pole_pull * 1.4).max(0.18);
        let loop_gain = 10.0_f32.powf(-3.0 / (f0 * t60)).clamp(0.92, 0.9994);

        self.loss_state = (1.0 - damping_p) * x + damping_p * self.loss_state;
        let mut feedback = self.loss_state * loop_gain;

        // Subtle fret buzz / slap rattle when amplitude exceeds clearance
        if params.fret_buzz_amount > 0.01 {
            let thresh = 0.75 - params.fret_buzz_amount * 0.55;
            let abs_fb = feedback.abs();
            if abs_fb > thresh {
                let excess = abs_fb - thresh;
                let rattle = self.rng.next_f32() * excess * params.fret_buzz_amount * 0.9;
                feedback = feedback.signum() * (thresh + excess * 0.35) + rattle;
            }
        }

        // Pick angle scrape transient noise decay
        if self.scrape_env > 0.0005 {
            let n = self.rng.next_f32();
            self.noise_lp_state += 0.35 * (n - self.noise_lp_state);
            feedback += self.noise_lp_state * self.scrape_env * 0.04;
            self.scrape_env *= 0.992;
        }

        // Soft stability clamp
        feedback = feedback.clamp(-1.8, 1.8);

        self.delay_line[self.write_idx] = feedback;
        self.write_idx = (self.write_idx + 1) % MAX_DELAY;

        // Track RMS-like energy envelope
        self.energy_env = self.energy_env * 0.9993 + feedback.abs() * 0.0007;
        if self.energy_env < 0.00008 && self.scrape_env < 0.0005 {
            self.is_active = false;
        }

        feedback
    }

    /// Samples string displacement at fractional position `pos_ratio` (x / L, measured from bridge)
    /// integrating across `aperture_ratio` (w_pu / L) to model finite pickup pole aperture width.
    #[inline]
    pub fn sample_with_aperture(&self, pos_ratio: f32, aperture_ratio: f32) -> f32 {
        if !self.is_active {
            return 0.0;
        }
        let f0 = self.effective_frequency(0.0);
        let period = (self.sample_rate / f0).clamp(8.0, (MAX_DELAY - 8) as f32);

        // 5-tap aperture integration simulates real sinc rolloff across magnetic pole width
        let half_w = aperture_ratio * 0.5;
        let offsets = [-1.0_f32, -0.5, 0.0, 0.5, 1.0];
        let weights = [0.12_f32, 0.22, 0.32, 0.22, 0.12];

        let mut sum = 0.0_f32;
        for i in 0..5 {
            let p = (pos_ratio + offsets[i] * half_w).clamp(0.01, 0.95);
            // Forward-minus-backward traveling wave approximation at coordinate p
            let d_fwd = (p * period).clamp(2.0, (MAX_DELAY - 8) as f32);
            let d_bwd = ((1.0 - p) * period).clamp(2.0, (MAX_DELAY - 8) as f32);
            let disp = self.read_fractional(d_fwd) - self.read_fractional(d_bwd);
            sum += disp * weights[i];
        }
        sum
    }
}
