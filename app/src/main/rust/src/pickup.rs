//! Real electromagnetic guitar pickup physics simulation.
//!
//! Includes:
//! - Faraday's Law velocity sensitivity: V_emf(t) ~ -dPhi/dt
//! - Magnetic dipole flux nonlinearity vs. pole-piece distance d (mm)
//! - Single-coil vs. Humbucker dual-coil aperture comb + coil split
//! - Bilinear-transform RLC resonant circuit (L, R, C_coil + C_cable, volume & tone pot loading)
//! - 5-way pickup selector (Neck, Parallel, Bridge, Series, Out-of-Phase)
//! - 50 Hz / 60 Hz mains hum injection (cancelled by humbuckers)

use crate::params::{EngineParams, PickupSelector, PickupType};
use std::f32::consts::{PI, TAU};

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

    /// Bilinear transform 2nd-order lowpass for RLC resonant circuit.
    fn set_lowpass_rlc(&mut self, sample_rate: f32, fc_hz: f32, q: f32) {
        let fc = fc_hz.clamp(250.0, sample_rate * 0.44);
        let q_safe = q.clamp(0.45, 8.0);
        let w0 = TAU * fc / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q_safe);

        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 - cos_w0) * 0.5) / a0;
        self.b1 = (1.0 - cos_w0) / a0;
        self.b2 = ((1.0 - cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }
}

pub struct PickupCircuit {
    sample_rate: f32,
    prev_flux_neck: f32,
    prev_flux_bridge: f32,
    rlc_biquad: Biquad,
    tone_lp_state: f32,
    hum_phase: f32,
    last_fc: f32,
    last_q: f32,
}

impl PickupCircuit {
    pub fn new(sample_rate: f32) -> Self {
        let mut s = Self {
            sample_rate,
            prev_flux_neck: 0.0,
            prev_flux_bridge: 0.0,
            rlc_biquad: Biquad::default(),
            tone_lp_state: 0.0,
            hum_phase: 0.0,
            last_fc: 0.0,
            last_q: 0.0,
        };
        s.update_rlc(&EngineParams::default());
        s
    }

    /// Computes magnetic flux Phi(y) using inverse-square dipole approximation:
    /// Phi(y) = 1 / (d_norm - s*y)^2 - 1 / d_norm^2
    /// Smaller pole distance `d_mm` creates stronger output and asymmetric even harmonics.
    #[inline]
    fn magnetic_flux(&self, displacement: f32, pole_distance_mm: f32) -> f32 {
        let d = pole_distance_mm.clamp(1.0, 10.0);
        // Scale normalized displacement (~ -1..1) into realistic millimeter excursion (~0.65 mm max)
        let y_mm = (displacement * 0.58).clamp(-d * 0.72, d * 0.72);
        let denom = (d - y_mm).max(0.35);
        let raw = (1.0 / (denom * denom)) - (1.0 / (d * d));
        // Normalize gain so 3mm distance stays in a comfortable linear headroom region
        raw * (d * d) * 0.65
    }

    /// Recomputes bilinear-transform RLC coefficients when electrical parameters change.
    pub fn update_rlc(&mut self, params: &EngineParams) {
        // Effective L and R depend on pickup selector wiring
        let (l_mult, r_mult) = match params.pickup_selector {
            PickupSelector::BothParallel => (0.55, 0.52),
            PickupSelector::BothSeries => (1.85, 1.92),
            PickupSelector::BothOutOfPhase => (0.62, 0.60),
            PickupSelector::Bridge => {
                if params.bridge_type == PickupType::Humbucker && !params.coil_split {
                    (1.35, 1.28)
                } else {
                    (0.95, 0.96)
                }
            }
            PickupSelector::Neck => {
                if params.neck_type == PickupType::Humbucker && !params.coil_split {
                    (1.25, 1.20)
                } else {
                    (1.0, 1.0)
                }
            }
        };

        let l_h = (params.inductance_h * l_mult).clamp(0.8, 18.0);
        let r_ohm = (params.resistance_ohm * r_mult).clamp(1500.0, 32000.0);

        // Total parallel capacitance: coil + cable + fraction of tone cap when tone pot rolls down
        let c_coil_f = params.coil_cap_pf * 1e-12;
        let c_cable_f = params.cable_cap_pf * 1e-12;
        let tone_engaged = (1.0 - params.tone_pot).clamp(0.0, 1.0);
        let c_tone_f = params.tone_cap_nf * 1e-9 * tone_engaged.powf(2.4);
        let c_tot_f = (c_coil_f + c_cable_f + c_tone_f).max(120e-12);

        // Pot loading: 250k for single-coil, 500k for humbucker
        let pot_base = if params.bridge_type == PickupType::Humbucker
            || params.neck_type == PickupType::Humbucker
        {
            500_000.0
        } else {
            250_000.0
        };
        let r_load = pot_base * (0.25 + 0.75 * params.volume_pot);

        // RLC resonant frequency: f0 = 1 / (2*pi*sqrt(L*C))
        let fc_hz = 1.0 / (TAU * (l_h * c_tot_f).sqrt());
        let w0 = TAU * fc_hz;

        // Quality factor Q considering winding resistance and parallel pot load
        let inv_q = w0 * (r_ohm * c_tot_f + l_h / r_load);
        let q = (1.0 / inv_q.max(0.12)).clamp(0.55, 6.2);

        if (fc_hz - self.last_fc).abs() > 1.0 || (q - self.last_q).abs() > 0.02 {
            self.rlc_biquad.set_lowpass_rlc(self.sample_rate, fc_hz, q);
            self.last_fc = fc_hz;
            self.last_q = q;
        }
    }

    /// Processes the raw neck & bridge string displacements through Faraday velocity sensing,
    /// wiring selector, optional mains hum, RLC resonant filter, and tone pot RC rolloff.
    #[inline]
    pub fn process(&mut self, neck_disp: f32, bridge_disp: f32, params: &EngineParams) -> f32 {
        // Magnetic flux + Faraday's Law derivative V = -dPhi/dt
        let flux_n = self.magnetic_flux(neck_disp, params.pole_distance_mm);
        let flux_b = self.magnetic_flux(bridge_disp, params.pole_distance_mm);

        let emf_scale = 0.085;
        let emf_n = (flux_n - self.prev_flux_neck) * (self.sample_rate * 0.00025) * emf_scale;
        let emf_b = (flux_b - self.prev_flux_bridge) * (self.sample_rate * 0.00025) * emf_scale;
        self.prev_flux_neck = flux_n;
        self.prev_flux_bridge = flux_b;

        let mut sig = match params.pickup_selector {
            PickupSelector::Neck => emf_n,
            PickupSelector::Bridge => emf_b,
            PickupSelector::BothParallel => (emf_n + emf_b) * 0.62,
            PickupSelector::BothSeries => (emf_n + emf_b) * 0.92,
            PickupSelector::BothOutOfPhase => (emf_n - emf_b) * 0.85,
        };

        // Optional 50 Hz / 60 Hz mains hum (cancelled in humbucker mode when not split)
        if params.mains_hum_enabled {
            let hum_freq = if params.mains_hum_60hz { 60.0 } else { 50.0 };
            self.hum_phase += hum_freq / self.sample_rate;
            if self.hum_phase >= 1.0 {
                self.hum_phase -= 1.0;
            }
            let p = self.hum_phase * TAU;
            let hum_raw = 0.55 * p.sin() + 0.30 * (3.0 * p).sin() + 0.15 * (5.0 * p).sin();

            let is_hum_cancelling = match params.pickup_selector {
                PickupSelector::Neck => params.neck_type == PickupType::Humbucker && !params.coil_split,
                PickupSelector::Bridge => params.bridge_type == PickupType::Humbucker && !params.coil_split,
                PickupSelector::BothParallel | PickupSelector::BothSeries | PickupSelector::BothOutOfPhase => true,
            };
            let hum_gain = if is_hum_cancelling { 0.0012 } else { 0.018 };
            sig += hum_raw * hum_gain;
        }

        // RLC resonant peak + high-frequency rolloff
        let mut out = self.rlc_biquad.process(sig);

        // Passive tone pot RC lowpass
        let tone_cutoff = 450.0 + params.tone_pot.powf(2.0) * 14500.0;
        let rc_alpha = (1.0 - (-TAU * tone_cutoff / self.sample_rate).exp()).clamp(0.01, 0.99);
        self.tone_lp_state += rc_alpha * (out - self.tone_lp_state);
        out = self.tone_lp_state * params.volume_pot;

        // Subtle safety bound against extreme resonance spikes
        out.clamp(-2.5, 2.5)
    }

    pub fn get_effective_resonance_hz(&self) -> f32 {
        self.last_fc
    }

    pub fn get_effective_q(&self) -> f32 {
        self.last_q
    }
}
