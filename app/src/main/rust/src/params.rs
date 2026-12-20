//! Shared parameter types, enums, and defaults for the PhysiGuitar DSP engine.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ArticulationMode {
    Pick = 0,
    Fingerstyle = 1,
    Thumb = 2,
    Slap = 3,
}

impl ArticulationMode {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Fingerstyle,
            2 => Self::Thumb,
            3 => Self::Slap,
            _ => Self::Pick,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum HarmonicMode {
    Off = 0,
    Octave12 = 1,
    Fifth7 = 2,
    DoubleOctave5 = 3,
    Pinch = 4,
}

impl HarmonicMode {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Octave12,
            2 => Self::Fifth7,
            3 => Self::DoubleOctave5,
            4 => Self::Pinch,
            _ => Self::Off,
        }
    }

    /// Fractional node position along the string (0.0..1.0), if active.
    pub fn node_ratio(self) -> Option<f32> {
        match self {
            Self::Off => None,
            Self::Octave12 => Some(0.5),
            Self::Fifth7 => Some(1.0 / 3.0),
            Self::DoubleOctave5 => Some(0.25),
            Self::Pinch => Some(0.2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PickupSelector {
    Neck = 0,
    BothParallel = 1,
    Bridge = 2,
    BothSeries = 3,
    BothOutOfPhase = 4,
}

impl PickupSelector {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::BothParallel,
            2 => Self::Bridge,
            3 => Self::BothSeries,
            4 => Self::BothOutOfPhase,
            _ => Self::Neck,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PickupType {
    SingleCoil = 0,
    Humbucker = 1,
}

impl PickupType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Humbucker,
            _ => Self::SingleCoil,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum BodyType {
    Solid = 0,
    SemiHollow = 1,
    Acoustic = 2,
}

impl BodyType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::SemiHollow,
            2 => Self::Acoustic,
            _ => Self::Solid,
        }
    }
}

/// Complete real-time DSP parameter snapshot copied once per audio block.
#[derive(Clone, Copy, Debug)]
pub struct EngineParams {
    // Articulation
    pub articulation: ArticulationMode,
    pub palm_mute: bool,
    pub palm_mute_amount: f32, // 0.0..1.0
    pub legato_enabled: bool,
    pub slide_mode: bool,
    pub harmonic_mode: HarmonicMode,
    pub vibrato_enabled: bool,
    pub vibrato_rate_hz: f32,     // 1.0..10.0 Hz
    pub vibrato_depth_cents: f32, // 0.0..60.0 cents
    pub pick_position: f32,       // x_p / L (0.05..0.5)
    pub pick_hardness: f32,       // 0.0..1.0
    pub pick_angle_scrape: f32,   // 0.0..1.0
    pub fret_buzz_amount: f32,    // 0.0..1.0

    // String physics
    pub string_damping: f32,  // 0.0..1.0
    pub stiffness_b: f32,     // 0.0..1.0 scaled to physical dispersion B
    pub scale_length_mm: f32, // e.g., 648.0 mm (Fender) or 628.65 mm (Gibson)

    // Electromagnetic pickup physics
    pub pickup_selector: PickupSelector,
    pub neck_type: PickupType,
    pub bridge_type: PickupType,
    pub coil_split: bool,
    pub neck_pos: f32,         // x_pu / L (e.g., 0.24)
    pub bridge_pos: f32,       // x_pu / L (e.g., 0.065)
    pub pole_distance_mm: f32, // 1.0..8.0 mm (smaller = stronger flux nonlinearity & stratitis)
    pub aperture_width_mm: f32, // 3.0..18.0 mm
    pub inductance_h: f32,     // 1.5..10.0 H
    pub resistance_ohm: f32,   // 4000..16000 Ohm
    pub coil_cap_pf: f32,      // 50..350 pF
    pub cable_cap_pf: f32,     // 100..1200 pF
    pub volume_pot: f32,       // 0.0..1.0
    pub tone_pot: f32,         // 0.0..1.0
    pub tone_cap_nf: f32,      // 10..68 nF
    pub mains_hum_enabled: bool,
    pub mains_hum_60hz: bool,  // true = 60 Hz, false = 50 Hz

    // Body & Preamp
    pub body_type: BodyType,
    pub preamp_drive: f32,     // 0.0..1.0
    pub presence: f32,         // 0.0..1.0
    pub master_volume: f32,    // 0.0..1.0
}

impl Default for EngineParams {
    fn default() -> Self {
        Self {
            articulation: ArticulationMode::Pick,
            palm_mute: false,
            palm_mute_amount: 0.65,
            legato_enabled: false,
            slide_mode: false,
            harmonic_mode: HarmonicMode::Off,
            vibrato_enabled: false,
            vibrato_rate_hz: 5.5,
            vibrato_depth_cents: 18.0,
            pick_position: 0.14,
            pick_hardness: 0.68,
            pick_angle_scrape: 0.25,
            fret_buzz_amount: 0.15,

            string_damping: 0.28,
            stiffness_b: 0.22,
            scale_length_mm: 648.0,

            pickup_selector: PickupSelector::Neck,
            neck_type: PickupType::SingleCoil,
            bridge_type: PickupType::Humbucker,
            coil_split: false,
            neck_pos: 0.245,
            bridge_pos: 0.068,
            pole_distance_mm: 3.0,
            aperture_width_mm: 6.5,
            inductance_h: 3.2,
            resistance_ohm: 6400.0,
            coil_cap_pf: 120.0,
            cable_cap_pf: 450.0,
            volume_pot: 1.0,
            tone_pot: 0.85,
            tone_cap_nf: 22.0,
            mains_hum_enabled: false,
            mains_hum_60hz: true,

            body_type: BodyType::Solid,
            preamp_drive: 0.22,
            presence: 0.55,
            master_volume: 0.8,
        }
    }
}
