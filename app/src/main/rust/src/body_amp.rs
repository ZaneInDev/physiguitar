//! Guitar body modal resonators & asymmetric tube preamp stage.

use crate::params::{BodyType, EngineParams};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
struct BandpassMode {
    b0: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
    gain: f32,
}

impl BandpassMode {
    fn new(sample_rate: f32, freq_hz: f32, q: f32, gain: f32) -> Self {
        let w0 = TAU * freq_hz.clamp(40.0, sample_rate * 0.42) / sample_rate;
        let alpha = w0.sin() / (2.0 * q.max(0.5));
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            b2: -alpha / a0,
            a1: (-2.0 * w0.cos()) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
            gain,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y * self.gain
    }
}

pub struct BodyAndAmp {
    sample_rate: f32,
    modes: [BandpassMode; 4],
    presence_lp: f32,
    dc_x1: f32,
    dc_y1: f32,
}

impl BodyAndAmp {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            modes: [
                BandpassMode::new(sample_rate, 98.0, 5.2, 0.55),  // Helmholtz air cavity
                BandpassMode::new(sample_rate, 198.0, 6.0, 0.48), // Main top plate
                BandpassMode::new(sample_rate, 412.0, 4.5, 0.32), // Cross-dipole mode
                BandpassMode::new(sample_rate, 860.0, 3.8, 0.24), // Bridge / upper bout
            ],
            presence_lp: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
        }
    }

    #[inline]
    pub fn process(&mut self, input: f32, params: &EngineParams) -> f32 {
        // Body resonance blending
        let body_out = match params.body_type {
            BodyType::Solid => input,
            BodyType::SemiHollow => {
                let res = self.modes[0].process(input) * 0.65 + self.modes[1].process(input) * 0.55;
                input * 0.78 + res * 0.45
            }
            BodyType::Acoustic => {
                let res = self.modes[0].process(input)
                    + self.modes[1].process(input)
                    + self.modes[2].process(input)
                    + self.modes[3].process(input);
                input * 0.35 + res * 0.85
            }
        };

        // Asymmetric tube preamp saturation (even + odd harmonics)
        let drive = 1.0 + params.preamp_drive * 11.0;
        let driven = body_out * drive;
        let sat = if driven >= 0.0 {
            (driven * 1.15).tanh()
        } else {
            (driven * 0.92).tanh() * 1.06
        };

        // Gentle presence tilt (high-frequency emphasis)
        let p_alpha = (1.0 - (-TAU * 2200.0 / self.sample_rate).exp()).clamp(0.01, 0.99);
        self.presence_lp += p_alpha * (sat - self.presence_lp);
        let high = sat - self.presence_lp;
        let present = self.presence_lp + high * (0.65 + params.presence * 0.95);

        // DC blocker (prevents offset from asymmetric magnetic flux + tube stage)
        let dc_out = present - self.dc_x1 + 0.996 * self.dc_y1;
        self.dc_x1 = present;
        self.dc_y1 = dc_out;

        // Master gain & soft limiter
        (dc_out * params.master_volume * 0.88).clamp(-0.98, 0.98)
    }
}
