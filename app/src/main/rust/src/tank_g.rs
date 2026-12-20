//! Complete M-VAVE Tank-G multi-effects pedalboard simulation.
//!
//! Signal chain:
//!   Noise Gate -> 9-Slot Preamp + 3-Band EQ -> Modulation (Chorus/Phaser/Tremolo)
//!   -> Delay (Analog/Tape/Dual) -> Reverb (Room/Spring/Cloud) -> IR Cab (Off + 8 slots) -> Master

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TankGAmpType {
    UweTwins335 = 0,     // 1. Clean
    ArchetypeCW = 1,     // 2. Clean
    ThMarsVm410 = 2,     // 3. Overdrive
    Friedman100 = 3,     // 4. Overdrive
    BritPlex50 = 4,      // 5. Overdrive
    MarsFdHundred = 5,   // 6. Distortion
    PeaV534 = 6,         // 7. Distortion
    DieselHagan6 = 7,    // 8. Distortion
    Evh5150III = 8,      // 9. Distortion
}

impl TankGAmpType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::ArchetypeCW,
            2 => Self::ThMarsVm410,
            3 => Self::Friedman100,
            4 => Self::BritPlex50,
            5 => Self::MarsFdHundred,
            6 => Self::PeaV534,
            7 => Self::DieselHagan6,
            8 => Self::Evh5150III,
            _ => Self::UweTwins335,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TankGModType {
    Chorus = 0,
    Phaser = 1,
    Tremolo = 2,
}

impl TankGModType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Phaser,
            2 => Self::Tremolo,
            _ => Self::Chorus,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TankGDelayType {
    Analog = 0,
    Tape = 1,
    Dual = 2,
}

impl TankGDelayType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Tape,
            2 => Self::Dual,
            _ => Self::Analog,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TankGReverbType {
    Room = 0,
    Spring = 1,
    Cloud = 2,
}

impl TankGReverbType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Spring,
            2 => Self::Cloud,
            _ => Self::Room,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TankGCabType {
    Off = 0,
    VhtDeliverance4x12 = 1,
    Sperimental4x12 = 2,
    Electrovoice2x10 = 3,
    MesaBoogie4x12 = 4,
    FenderChamp1x8 = 5,
    FenderPrJunior1x10 = 6,
    Marshall1960V30 = 7,
    DiezelV30 = 8,
}

impl TankGCabType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::VhtDeliverance4x12,
            2 => Self::Sperimental4x12,
            3 => Self::Electrovoice2x10,
            4 => Self::MesaBoogie4x12,
            5 => Self::FenderChamp1x8,
            6 => Self::FenderPrJunior1x10,
            7 => Self::Marshall1960V30,
            8 => Self::DiezelV30,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TankGParams {
    pub enabled: bool,
    pub noise_gate_threshold: f32, // 0.0 = off, 0.0..1.0

    // Amp module
    pub amp_enabled: bool,
    pub amp_type: TankGAmpType,
    pub amp_gain: f32,   // 0.0..1.0
    pub amp_treble: f32, // 0.0..1.0 (0.5 = flat)
    pub amp_middle: f32, // 0.0..1.0
    pub amp_bass: f32,   // 0.0..1.0
    pub amp_volume: f32, // 0.0..1.0

    // Modulation module
    pub mod_enabled: bool,
    pub mod_type: TankGModType,
    pub mod_fx: f32,    // Mix/Depth 0.0..1.0
    pub mod_speed: f32, // Rate 0.0..1.0

    // Delay module
    pub delay_enabled: bool,
    pub delay_type: TankGDelayType,
    pub delay_mix: f32,  // Dry/Wet 0.0..1.0
    pub delay_time: f32, // Time & feedback 0.0..1.0

    // Reverb module
    pub reverb_enabled: bool,
    pub reverb_type: TankGReverbType,
    pub reverb_decay: f32, // 0.0..1.0
    pub reverb_mix: f32,   // 0.0..1.0

    // IR Cab module
    pub cab_type: TankGCabType,

    // Master output
    pub master_volume: f32, // 0.0..1.0
}

impl Default for TankGParams {
    fn default() -> Self {
        Self {
            enabled: true,
            noise_gate_threshold: 0.08,
            amp_enabled: true,
            amp_type: TankGAmpType::UweTwins335,
            amp_gain: 0.35,
            amp_treble: 0.55,
            amp_middle: 0.50,
            amp_bass: 0.52,
            amp_volume: 0.72,
            mod_enabled: false,
            mod_type: TankGModType::Chorus,
            mod_fx: 0.40,
            mod_speed: 0.35,
            delay_enabled: false,
            delay_type: TankGDelayType::Analog,
            delay_mix: 0.28,
            delay_time: 0.42,
            reverb_enabled: true,
            reverb_type: TankGReverbType::Room,
            reverb_decay: 0.38,
            reverb_mix: 0.24,
            cab_type: TankGCabType::MesaBoogie4x12,
            master_volume: 0.85,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    fn set_low_shelf(&mut self, sr: f32, fc: f32, gain_db: f32) {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = TAU * fc.clamp(30.0, sr * 0.42) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() * 0.5 * ((a + 1.0 / a) * 0.5 + 2.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    fn set_high_shelf(&mut self, sr: f32, fc: f32, gain_db: f32) {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = TAU * fc.clamp(500.0, sr * 0.44) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() * 0.5 * ((a + 1.0 / a) * 0.5 + 2.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    fn set_peaking(&mut self, sr: f32, fc: f32, q: f32, gain_db: f32) {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = TAU * fc.clamp(60.0, sr * 0.44) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.3));

        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    fn set_lowpass(&mut self, sr: f32, fc: f32, q: f32) {
        let w0 = TAU * fc.clamp(150.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.4));

        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 - cos_w0) * 0.5) / a0;
        self.b1 = (1.0 - cos_w0) / a0;
        self.b2 = ((1.0 - cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_highpass(&mut self, sr: f32, fc: f32, q: f32) {
        let w0 = TAU * fc.clamp(30.0, sr * 0.35) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.4));

        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 + cos_w0) * 0.5) / a0;
        self.b1 = -(1.0 + cos_w0) / a0;
        self.b2 = ((1.0 + cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }
}

#[derive(Clone, Copy, Default)]
struct Allpass1 {
    z1: f32,
}

impl Allpass1 {
    #[inline]
    fn process(&mut self, x: f32, a: f32) -> f32 {
        let y = -a * x + self.z1;
        self.z1 = x + a * y;
        y
    }
}

const CHORUS_BUF_LEN: usize = 4096;
const DELAY_BUF_LEN: usize = 48_000; // 1.0s max at 48 kHz
const COMB_LENS: [usize; 4] = [1557, 1617, 1491, 1422];
const AP_LENS: [usize; 2] = [225, 556];

pub struct TankGProcessor {
    sample_rate: f32,

    // Noise gate
    gate_env: f32,
    gate_gain: f32,

    // Amp EQ + preamp voicing
    eq_bass: Biquad,
    eq_mid: Biquad,
    eq_treble: Biquad,
    amp_pre_hp: Biquad,

    // Modulation
    mod_phase: f32,
    chorus_buf: Vec<f32>,
    chorus_idx: usize,
    phaser_stages: [Allpass1; 4],

    // Delay
    delay_buf: Vec<f32>,
    delay_idx: usize,
    delay_lp: f32,
    tape_wow_phase: f32,

    // Reverb (Schroeder/Moorer parallel combs + series allpasses)
    comb_bufs: [Vec<f32>; 4],
    comb_idxs: [usize; 4],
    comb_lps: [f32; 4],
    ap_bufs: [Vec<f32>; 2],
    ap_idxs: [usize; 2],

    // IR Cab approximation (HP + mid-peak + LP)
    cab_hp: Biquad,
    cab_mid: Biquad,
    cab_lp: Biquad,

    // Cached parameters to avoid redundant trig recomputation
    last_bass: f32,
    last_mid: f32,
    last_treble: f32,
    last_cab: TankGCabType,
    last_amp: TankGAmpType,
}

impl TankGProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let mut proc = Self {
            sample_rate,
            gate_env: 0.0,
            gate_gain: 1.0,
            eq_bass: Biquad::default(),
            eq_mid: Biquad::default(),
            eq_treble: Biquad::default(),
            amp_pre_hp: Biquad::default(),
            mod_phase: 0.0,
            chorus_buf: vec![0.0; CHORUS_BUF_LEN],
            chorus_idx: 0,
            phaser_stages: [Allpass1::default(); 4],
            delay_buf: vec![0.0; DELAY_BUF_LEN],
            delay_idx: 0,
            delay_lp: 0.0,
            tape_wow_phase: 0.0,
            comb_bufs: [
                vec![0.0; COMB_LENS[0]],
                vec![0.0; COMB_LENS[1]],
                vec![0.0; COMB_LENS[2]],
                vec![0.0; COMB_LENS[3]],
            ],
            comb_idxs: [0; 4],
            comb_lps: [0.0; 4],
            ap_bufs: [vec![0.0; AP_LENS[0]], vec![0.0; AP_LENS[1]]],
            ap_idxs: [0; 2],
            cab_hp: Biquad::default(),
            cab_mid: Biquad::default(),
            cab_lp: Biquad::default(),
            last_bass: -1.0,
            last_mid: -1.0,
            last_treble: -1.0,
            last_cab: TankGCabType::Off,
            last_amp: TankGAmpType::UweTwins335,
        };
        proc.update_filters(&TankGParams::default());
        proc
    }

    pub fn update_filters(&mut self, p: &TankGParams) {
        if (p.amp_bass - self.last_bass).abs() > 0.005
            || (p.amp_middle - self.last_mid).abs() > 0.005
            || (p.amp_treble - self.last_treble).abs() > 0.005
            || p.amp_type != self.last_amp
        {
            let bass_db = (p.amp_bass - 0.5) * 18.0;
            let mid_db = (p.amp_middle - 0.5) * 16.0;
            let treble_db = (p.amp_treble - 0.5) * 18.0;

            self.eq_bass.set_low_shelf(self.sample_rate, 140.0, bass_db);
            self.eq_mid.set_peaking(self.sample_rate, 720.0, 1.1, mid_db);
            self.eq_treble.set_high_shelf(self.sample_rate, 2800.0, treble_db);

            // Tightness highpass before preamp clipping (tighter for high-gain amps)
            let pre_hp_hz = match p.amp_type {
                TankGAmpType::UweTwins335 | TankGAmpType::ArchetypeCW => 55.0,
                TankGAmpType::ThMarsVm410 | TankGAmpType::Friedman100 | TankGAmpType::BritPlex50 => 95.0,
                _ => 130.0,
            };
            self.amp_pre_hp.set_highpass(self.sample_rate, pre_hp_hz, 0.707);

            self.last_bass = p.amp_bass;
            self.last_mid = p.amp_middle;
            self.last_treble = p.amp_treble;
            self.last_amp = p.amp_type;
        }

        if p.cab_type != self.last_cab {
            // Tuned filter profiles matching the 8 official Tank-G factory IR cab slots
            let (hp_hz, mid_hz, mid_db, lp_hz, lp_q) = match p.cab_type {
                TankGCabType::Off => (30.0, 1000.0, 0.0, 18000.0, 0.7),
                TankGCabType::VhtDeliverance4x12 => (90.0, 2100.0, 2.5, 4800.0, 1.1),
                TankGCabType::Sperimental4x12 => (82.0, 1400.0, 1.8, 5200.0, 0.9),
                TankGCabType::Electrovoice2x10 => (110.0, 2600.0, 3.0, 5600.0, 0.85),
                TankGCabType::MesaBoogie4x12 => (75.0, 2400.0, 3.5, 4400.0, 1.35),
                TankGCabType::FenderChamp1x8 => (165.0, 1700.0, 4.2, 4100.0, 1.2),
                TankGCabType::FenderPrJunior1x10 => (125.0, 1900.0, 2.8, 4900.0, 0.95),
                TankGCabType::Marshall1960V30 => (88.0, 2850.0, 4.0, 4650.0, 1.4),
                TankGCabType::DiezelV30 => (70.0, 2200.0, 3.8, 4300.0, 1.45),
            };
            self.cab_hp.set_highpass(self.sample_rate, hp_hz, 0.75);
            self.cab_mid.set_peaking(self.sample_rate, mid_hz, 1.3, mid_db);
            self.cab_lp.set_lowpass(self.sample_rate, lp_hz, lp_q);
            self.last_cab = p.cab_type;
        }
    }

    #[inline]
    fn read_chorus_interp(&self, delay_samples: f32) -> f32 {
        let d = delay_samples.clamp(2.0, (CHORUS_BUF_LEN - 4) as f32);
        let d_int = d.floor() as usize;
        let frac = d - d_int as f32;
        let i0 = (self.chorus_idx + CHORUS_BUF_LEN - d_int) % CHORUS_BUF_LEN;
        let i1 = (i0 + CHORUS_BUF_LEN - 1) % CHORUS_BUF_LEN;
        self.chorus_buf[i0] * (1.0 - frac) + self.chorus_buf[i1] * frac
    }

    #[inline]
    fn read_delay_interp(&self, delay_samples: f32) -> f32 {
        let d = delay_samples.clamp(4.0, (DELAY_BUF_LEN - 4) as f32);
        let d_int = d.floor() as usize;
        let frac = d - d_int as f32;
        let i0 = (self.delay_idx + DELAY_BUF_LEN - d_int) % DELAY_BUF_LEN;
        let i1 = (i0 + DELAY_BUF_LEN - 1) % DELAY_BUF_LEN;
        self.delay_buf[i0] * (1.0 - frac) + self.delay_buf[i1] * frac
    }

    #[inline]
    pub fn process(&mut self, input: f32, p: &TankGParams) -> f32 {
        if !p.enabled {
            return input;
        }

        let mut x = input;

        // 1. Noise Gate
        if p.noise_gate_threshold > 0.01 {
            let abs_x = x.abs();
            let env_coeff = if abs_x > self.gate_env { 0.02 } else { 0.0005 };
            self.gate_env += env_coeff * (abs_x - self.gate_env);
            let thresh = p.noise_gate_threshold * p.noise_gate_threshold * 0.25;
            let target_g = if self.gate_env >= thresh { 1.0 } else { 0.0 };
            let g_coeff = if target_g > self.gate_gain { 0.03 } else { 0.0012 };
            self.gate_gain += g_coeff * (target_g - self.gate_gain);
            x *= self.gate_gain;
        }

        // 2. 9-Slot Preamp + 3-Band EQ
        if p.amp_enabled {
            let pre = self.amp_pre_hp.process(x);
            let (base_drive, asym, makeup) = match p.amp_type {
                TankGAmpType::UweTwins335 => (1.3, 0.05, 0.92),
                TankGAmpType::ArchetypeCW => (1.8, 0.08, 0.88),
                TankGAmpType::ThMarsVm410 => (4.2, 0.14, 0.72),
                TankGAmpType::Friedman100 => (5.6, 0.16, 0.68),
                TankGAmpType::BritPlex50 => (6.8, 0.18, 0.64),
                TankGAmpType::MarsFdHundred => (10.5, 0.22, 0.56),
                TankGAmpType::PeaV534 => (14.0, 0.24, 0.52),
                TankGAmpType::DieselHagan6 => (17.5, 0.20, 0.50),
                TankGAmpType::Evh5150III => (21.0, 0.25, 0.48),
            };
            let drive = base_drive * (0.25 + p.amp_gain * 1.45);
            let driven = pre * drive + asym * (pre * pre).min(0.4);
            // Smooth multi-stage tube-like saturation
            let sat = (driven * 0.85).tanh() * makeup;
            let eq1 = self.eq_bass.process(sat);
            let eq2 = self.eq_mid.process(eq1);
            let eq3 = self.eq_treble.process(eq2);
            x = eq3 * (p.amp_volume * 1.25);
        }

        // 3. Modulation (Chorus / Phaser / Tremolo)
        if p.mod_enabled && p.mod_fx > 0.01 {
            let rate_hz = 0.25 + p.mod_speed * 6.5;
            self.mod_phase += rate_hz / self.sample_rate;
            if self.mod_phase >= 1.0 {
                self.mod_phase -= 1.0;
            }
            let lfo = (self.mod_phase * TAU).sin();

            match p.mod_type {
                TankGModType::Chorus => {
                    self.chorus_buf[self.chorus_idx] = x;
                    let delay_ms = 11.0 + lfo * (4.5 * p.mod_fx);
                    let wet = self.read_chorus_interp(delay_ms * 0.001 * self.sample_rate);
                    self.chorus_idx = (self.chorus_idx + 1) % CHORUS_BUF_LEN;
                    x = x * (1.0 - p.mod_fx * 0.5) + wet * (p.mod_fx * 0.6);
                }
                TankGModType::Phaser => {
                    let a = 0.25 + 0.55 * (lfo * 0.5 + 0.5) * p.mod_fx;
                    let mut ph = x;
                    for st in &mut self.phaser_stages {
                        ph = st.process(ph, a);
                    }
                    x = x * (1.0 - p.mod_fx * 0.45) + ph * (p.mod_fx * 0.55);
                }
                TankGModType::Tremolo => {
                    let amp_mod = 1.0 - p.mod_fx * (0.5 + 0.5 * lfo);
                    x *= amp_mod;
                }
            }
        }

        // 4. Delay (Analog / Tape / Dual)
        if p.delay_enabled && p.delay_mix > 0.01 {
            let base_delay_s = 0.08 + p.delay_time * 0.72;
            let feedback = (0.20 + p.delay_time * 0.52).clamp(0.15, 0.78);

            let delayed = match p.delay_type {
                TankGDelayType::Analog => {
                    let raw = self.read_delay_interp(base_delay_s * self.sample_rate);
                    self.delay_lp += 0.22 * (raw - self.delay_lp);
                    (self.delay_lp * 1.1).tanh() * 0.9
                }
                TankGDelayType::Tape => {
                    self.tape_wow_phase += 0.65 / self.sample_rate;
                    if self.tape_wow_phase >= 1.0 {
                        self.tape_wow_phase -= 1.0;
                    }
                    let wow = (self.tape_wow_phase * TAU).sin() * 0.0022 * self.sample_rate;
                    let raw = self.read_delay_interp(base_delay_s * self.sample_rate + wow);
                    self.delay_lp += 0.16 * (raw - self.delay_lp);
                    (self.delay_lp * 1.25).tanh() * 0.85
                }
                TankGDelayType::Dual => {
                    let t1 = self.read_delay_interp(base_delay_s * self.sample_rate);
                    let t2 = self.read_delay_interp((base_delay_s * 0.618) * self.sample_rate);
                    let raw = t1 * 0.62 + t2 * 0.48;
                    self.delay_lp += 0.42 * (raw - self.delay_lp);
                    self.delay_lp
                }
            };

            self.delay_buf[self.delay_idx] = (x + delayed * feedback).clamp(-1.8, 1.8);
            self.delay_idx = (self.delay_idx + 1) % DELAY_BUF_LEN;
            x = x * (1.0 - p.delay_mix * 0.4) + delayed * p.delay_mix;
        }

        // 5. Reverb (Room / Spring / Cloud)
        if p.reverb_enabled && p.reverb_mix > 0.01 {
            let (fb_base, damp, ap_g, wet_scale) = match p.reverb_type {
                TankGReverbType::Room => (0.68 + p.reverb_decay * 0.18, 0.35, 0.5, 0.45),
                TankGReverbType::Spring => (0.74 + p.reverb_decay * 0.16, 0.18, 0.68, 0.52),
                TankGReverbType::Cloud => (0.82 + p.reverb_decay * 0.14, 0.48, 0.62, 0.65),
            };

            let mut rev = 0.0_f32;
            for i in 0..4 {
                let idx = self.comb_idxs[i];
                let out = self.comb_bufs[i][idx];
                self.comb_lps[i] = out * (1.0 - damp) + self.comb_lps[i] * damp;
                self.comb_bufs[i][idx] = (x * 0.25 + self.comb_lps[i] * fb_base).clamp(-1.5, 1.5);
                self.comb_idxs[i] = (idx + 1) % COMB_LENS[i];
                rev += out;
            }
            rev *= 0.28;

            for i in 0..2 {
                let idx = self.ap_idxs[i];
                let buf_out = self.ap_bufs[i][idx];
                let y = -rev + buf_out;
                self.ap_bufs[i][idx] = (rev + buf_out * ap_g).clamp(-1.5, 1.5);
                self.ap_idxs[i] = (idx + 1) % AP_LENS[i];
                rev = y;
            }

            x = x * (1.0 - p.reverb_mix * 0.35) + rev * (p.reverb_mix * wet_scale * 1.4);
        }

        // 6. IR Cab Simulation (Off + 8 factory cab profiles)
        if p.cab_type != TankGCabType::Off {
            let c1 = self.cab_hp.process(x);
            let c2 = self.cab_mid.process(c1);
            x = self.cab_lp.process(c2);
        }

        // 7. Master Output
        (x * p.master_volume).clamp(-0.98, 0.98)
    }
}
