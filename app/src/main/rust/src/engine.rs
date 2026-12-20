//! 6-string polyphonic guitar DSP engine orchestrating waveguides, pickups, body, and Tank-G FX.

use crate::body_amp::BodyAndAmp;
use crate::params::{EngineParams, PickupType};
use crate::pickup::PickupCircuit;
use crate::tank_g::{TankGParams, TankGProcessor};
use crate::waveguide::GuitarString;

pub const NUM_STRINGS: usize = 6;
pub const SCOPE_SIZE: usize = 256;

/// Standard E2-A2-D3-G3-B3-E4 tuning frequencies in Hz.
pub const STANDARD_TUNING: [f32; NUM_STRINGS] = [
    82.4069,  // E2
    110.0000, // A2
    146.8324, // D3
    195.9977, // G3
    246.9417, // B3
    329.6276, // E4
];

/// Relative gauge stiffness factors (heavier bass strings have higher inharmonicity B).
const GAUGE_FACTORS: [f32; NUM_STRINGS] = [1.65, 1.42, 1.18, 0.92, 0.72, 0.58];

pub struct GuitarEngine {
    sample_rate: f32,
    strings: [GuitarString; NUM_STRINGS],
    pickup: PickupCircuit,
    body_amp: BodyAndAmp,
    tank_g: TankGProcessor,
    scope_buffer: [f32; SCOPE_SIZE],
    scope_idx: usize,
    last_sympathetic: f32,
}

impl GuitarEngine {
    pub fn new(sample_rate: f32) -> Self {
        let strings = [
            GuitarString::new(sample_rate, STANDARD_TUNING[0], GAUGE_FACTORS[0], 101),
            GuitarString::new(sample_rate, STANDARD_TUNING[1], GAUGE_FACTORS[1], 202),
            GuitarString::new(sample_rate, STANDARD_TUNING[2], GAUGE_FACTORS[2], 303),
            GuitarString::new(sample_rate, STANDARD_TUNING[3], GAUGE_FACTORS[3], 404),
            GuitarString::new(sample_rate, STANDARD_TUNING[4], GAUGE_FACTORS[4], 505),
            GuitarString::new(sample_rate, STANDARD_TUNING[5], GAUGE_FACTORS[5], 606),
        ];
        Self {
            sample_rate,
            strings,
            pickup: PickupCircuit::new(sample_rate),
            body_amp: BodyAndAmp::new(sample_rate),
            tank_g: TankGProcessor::new(sample_rate),
            scope_buffer: [0.0; SCOPE_SIZE],
            scope_idx: 0,
            last_sympathetic: 0.0,
        }
    }

    pub fn set_tuning(&mut self, freqs: &[f32; NUM_STRINGS]) {
        for i in 0..NUM_STRINGS {
            self.strings[i].set_open_freq(freqs[i]);
        }
    }

    pub fn pluck(&mut self, string_idx: usize, fret: f32, velocity: f32, params: &EngineParams) {
        if string_idx < NUM_STRINGS {
            self.strings[string_idx].pluck(fret, velocity, params);
        }
    }

    pub fn set_fret(&mut self, string_idx: usize, fret: f32, slide: bool) {
        if string_idx < NUM_STRINGS {
            self.strings[string_idx].set_fret(fret, slide);
        }
    }

    pub fn set_bend(&mut self, string_idx: usize, semitones: f32) {
        if string_idx < NUM_STRINGS {
            self.strings[string_idx].set_bend(semitones);
        }
    }

    pub fn mute_string(&mut self, string_idx: usize) {
        if string_idx < NUM_STRINGS {
            self.strings[string_idx].mute();
        }
    }

    pub fn mute_all(&mut self) {
        for s in &mut self.strings {
            s.mute();
        }
    }

    pub fn copy_scope(&self, dst: &mut [f32]) {
        let len = dst.len().min(SCOPE_SIZE);
        for i in 0..len {
            let idx = (self.scope_idx + i) % SCOPE_SIZE;
            dst[i] = self.scope_buffer[idx];
        }
    }

    pub fn get_pickup_diagnostics(&self) -> (f32, f32) {
        (
            self.pickup.get_effective_resonance_hz(),
            self.pickup.get_effective_q(),
        )
    }

    /// Renders `out.len()` mono float PCM samples.
    pub fn render(&mut self, out: &mut [f32], params: &EngineParams, tank_g_params: &TankGParams) {
        self.pickup.update_rlc(params);
        self.tank_g.update_filters(tank_g_params);

        let scale_mm = params.scale_length_mm.max(500.0);
        let aperture_ratio = (params.aperture_width_mm / scale_mm).clamp(0.004, 0.06);
        let humbucker_spacing_ratio = (18.0 / scale_mm).clamp(0.015, 0.045);

        let neck_is_hb = params.neck_type == PickupType::Humbucker && !params.coil_split;
        let bridge_is_hb = params.bridge_type == PickupType::Humbucker && !params.coil_split;

        for sample_slot in out.iter_mut() {
            let mut neck_sum = 0.0_f32;
            let mut bridge_sum = 0.0_f32;
            let mut bridge_energy = 0.0_f32;

            for s in &mut self.strings {
                let raw_b = s.tick(params);
                bridge_energy += raw_b;

                let n1 = s.sample_with_aperture(params.neck_pos, aperture_ratio);
                let n_disp = if neck_is_hb {
                    let n2 = s.sample_with_aperture(
                        (params.neck_pos + humbucker_spacing_ratio).min(0.45),
                        aperture_ratio,
                    );
                    (n1 + n2) * 0.56
                } else {
                    n1
                };
                neck_sum += n_disp;

                let b1 = s.sample_with_aperture(params.bridge_pos, aperture_ratio);
                let b_disp = if bridge_is_hb {
                    let b2 = s.sample_with_aperture(
                        (params.bridge_pos + humbucker_spacing_ratio).min(0.30),
                        aperture_ratio,
                    );
                    (b1 + b2) * 0.56
                } else {
                    b1
                };
                bridge_sum += b_disp;
            }

            let symp = bridge_energy * 0.0005;
            self.last_sympathetic = self.last_sympathetic * 0.99 + symp * 0.01;

            let pu_out = self.pickup.process(
                neck_sum + self.last_sympathetic,
                bridge_sum + self.last_sympathetic,
                params,
            );

            let body_stage = self.body_amp.process(pu_out, params);
            let final_sample = self.tank_g.process(body_stage, tank_g_params);
            *sample_slot = final_sample;

            self.scope_buffer[self.scope_idx] = final_sample;
            self.scope_idx = (self.scope_idx + 1) % SCOPE_SIZE;
        }
    }
}
