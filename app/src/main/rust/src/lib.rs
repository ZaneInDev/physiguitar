//! JNI entry points for the PhysiGuitar Rust DSP backend.

mod body_amp;
mod engine;
mod params;
mod pickup;
mod tank_g;
mod waveguide;

use engine::{GuitarEngine, NUM_STRINGS, SCOPE_SIZE};
use jni::objects::{JClass, JFloatArray};
use jni::sys::{jboolean, jfloat, jint, jlong};
use jni::JNIEnv;
use params::{ArticulationMode, BodyType, EngineParams, HarmonicMode, PickupSelector, PickupType};
use std::sync::{Arc, Mutex};
use tank_g::{
    TankGAmpType, TankGCabType, TankGDelayType, TankGModType, TankGParams, TankGReverbType,
};

struct EngineHandle {
    engine: Mutex<GuitarEngine>,
    params: Mutex<EngineParams>,
    tank_g: Mutex<TankGParams>,
}

fn with_handle<R>(ptr: jlong, f: impl FnOnce(&EngineHandle) -> R) -> Option<R> {
    if ptr == 0 {
        return None;
    }
    let handle = unsafe { &*(ptr as *const EngineHandle) };
    Some(f(handle))
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
    sample_rate: jfloat,
) -> jlong {
    let sr = if sample_rate > 8000.0 { sample_rate } else { 48000.0 };
    let handle = Arc::new(EngineHandle {
        engine: Mutex::new(GuitarEngine::new(sr)),
        params: Mutex::new(EngineParams::default()),
        tank_g: Mutex::new(TankGParams::default()),
    });
    Arc::into_raw(handle) as jlong
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) {
    if ptr != 0 {
        unsafe {
            let _ = Arc::from_raw(ptr as *const EngineHandle);
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativePluck(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    string_idx: jint,
    fret: jfloat,
    velocity: jfloat,
) {
    with_handle(ptr, |h| {
        let p = *h.params.lock().unwrap();
        if let Ok(mut eng) = h.engine.lock() {
            eng.pluck(string_idx as usize, fret, velocity, &p);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeSetFret(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    string_idx: jint,
    fret: jfloat,
    slide: jboolean,
) {
    with_handle(ptr, |h| {
        if let Ok(mut eng) = h.engine.lock() {
            eng.set_fret(string_idx as usize, fret, slide != 0);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeSetBend(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    string_idx: jint,
    semitones: jfloat,
) {
    with_handle(ptr, |h| {
        if let Ok(mut eng) = h.engine.lock() {
            eng.set_bend(string_idx as usize, semitones);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeMuteString(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    string_idx: jint,
) {
    with_handle(ptr, |h| {
        if let Ok(mut eng) = h.engine.lock() {
            eng.mute_string(string_idx as usize);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeMuteAll(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) {
    with_handle(ptr, |h| {
        if let Ok(mut eng) = h.engine.lock() {
            eng.mute_all();
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeSetTuning(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    freqs_array: JFloatArray,
) {
    let mut freqs = [0.0_f32; NUM_STRINGS];
    if env.get_float_array_region(&freqs_array, 0, &mut freqs).is_ok() {
        with_handle(ptr, |h| {
            if let Ok(mut eng) = h.engine.lock() {
                eng.set_tuning(&freqs);
            }
        });
    }
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeUpdateArticulation(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    articulation_mode: jint,
    palm_mute: jboolean,
    palm_mute_amount: jfloat,
    legato_enabled: jboolean,
    slide_mode: jboolean,
    harmonic_mode: jint,
    vibrato_enabled: jboolean,
    vibrato_rate_hz: jfloat,
    vibrato_depth_cents: jfloat,
    pick_position: jfloat,
    pick_hardness: jfloat,
    pick_angle_scrape: jfloat,
    fret_buzz_amount: jfloat,
) {
    with_handle(ptr, |h| {
        if let Ok(mut p) = h.params.lock() {
            p.articulation = ArticulationMode::from_u32(articulation_mode as u32);
            p.palm_mute = palm_mute != 0;
            p.palm_mute_amount = palm_mute_amount.clamp(0.0, 1.0);
            p.legato_enabled = legato_enabled != 0;
            p.slide_mode = slide_mode != 0;
            p.harmonic_mode = HarmonicMode::from_u32(harmonic_mode as u32);
            p.vibrato_enabled = vibrato_enabled != 0;
            p.vibrato_rate_hz = vibrato_rate_hz.clamp(1.0, 10.0);
            p.vibrato_depth_cents = vibrato_depth_cents.clamp(0.0, 60.0);
            p.pick_position = pick_position.clamp(0.05, 0.5);
            p.pick_hardness = pick_hardness.clamp(0.0, 1.0);
            p.pick_angle_scrape = pick_angle_scrape.clamp(0.0, 1.0);
            p.fret_buzz_amount = fret_buzz_amount.clamp(0.0, 1.0);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeUpdatePickupPhysics(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    selector: jint,
    neck_type: jint,
    bridge_type: jint,
    coil_split: jboolean,
    neck_pos: jfloat,
    bridge_pos: jfloat,
    pole_distance_mm: jfloat,
    aperture_width_mm: jfloat,
    inductance_h: jfloat,
    resistance_ohm: jfloat,
    coil_cap_pf: jfloat,
    cable_cap_pf: jfloat,
    volume_pot: jfloat,
    tone_pot: jfloat,
    tone_cap_nf: jfloat,
    mains_hum_enabled: jboolean,
    mains_hum_60hz: jboolean,
) {
    with_handle(ptr, |h| {
        if let Ok(mut p) = h.params.lock() {
            p.pickup_selector = PickupSelector::from_u32(selector as u32);
            p.neck_type = PickupType::from_u32(neck_type as u32);
            p.bridge_type = PickupType::from_u32(bridge_type as u32);
            p.coil_split = coil_split != 0;
            p.neck_pos = neck_pos.clamp(0.12, 0.42);
            p.bridge_pos = bridge_pos.clamp(0.04, 0.16);
            p.pole_distance_mm = pole_distance_mm.clamp(1.0, 8.0);
            p.aperture_width_mm = aperture_width_mm.clamp(3.0, 18.0);
            p.inductance_h = inductance_h.clamp(1.2, 12.0);
            p.resistance_ohm = resistance_ohm.clamp(3000.0, 18000.0);
            p.coil_cap_pf = coil_cap_pf.clamp(40.0, 400.0);
            p.cable_cap_pf = cable_cap_pf.clamp(80.0, 1500.0);
            p.volume_pot = volume_pot.clamp(0.0, 1.0);
            p.tone_pot = tone_pot.clamp(0.0, 1.0);
            p.tone_cap_nf = tone_cap_nf.clamp(5.0, 100.0);
            p.mains_hum_enabled = mains_hum_enabled != 0;
            p.mains_hum_60hz = mains_hum_60hz != 0;
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeUpdateStringAndAmp(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    string_damping: jfloat,
    stiffness_b: jfloat,
    scale_length_mm: jfloat,
    body_type: jint,
    preamp_drive: jfloat,
    presence: jfloat,
    master_volume: jfloat,
) {
    with_handle(ptr, |h| {
        if let Ok(mut p) = h.params.lock() {
            p.string_damping = string_damping.clamp(0.0, 1.0);
            p.stiffness_b = stiffness_b.clamp(0.0, 1.0);
            p.scale_length_mm = scale_length_mm.clamp(580.0, 700.0);
            p.body_type = BodyType::from_u32(body_type as u32);
            p.preamp_drive = preamp_drive.clamp(0.0, 1.0);
            p.presence = presence.clamp(0.0, 1.0);
            p.master_volume = master_volume.clamp(0.0, 1.0);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeUpdateTankG(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    enabled: jboolean,
    noise_gate_threshold: jfloat,
    amp_enabled: jboolean,
    amp_type: jint,
    amp_gain: jfloat,
    amp_treble: jfloat,
    amp_middle: jfloat,
    amp_bass: jfloat,
    amp_volume: jfloat,
    mod_enabled: jboolean,
    mod_type: jint,
    mod_fx: jfloat,
    mod_speed: jfloat,
    delay_enabled: jboolean,
    delay_type: jint,
    delay_mix: jfloat,
    delay_time: jfloat,
    reverb_enabled: jboolean,
    reverb_type: jint,
    reverb_decay: jfloat,
    reverb_mix: jfloat,
    cab_type: jint,
    master_volume: jfloat,
) {
    with_handle(ptr, |h| {
        if let Ok(mut tg) = h.tank_g.lock() {
            tg.enabled = enabled != 0;
            tg.noise_gate_threshold = noise_gate_threshold.clamp(0.0, 1.0);
            tg.amp_enabled = amp_enabled != 0;
            tg.amp_type = TankGAmpType::from_u32(amp_type as u32);
            tg.amp_gain = amp_gain.clamp(0.0, 1.0);
            tg.amp_treble = amp_treble.clamp(0.0, 1.0);
            tg.amp_middle = amp_middle.clamp(0.0, 1.0);
            tg.amp_bass = amp_bass.clamp(0.0, 1.0);
            tg.amp_volume = amp_volume.clamp(0.0, 1.0);
            tg.mod_enabled = mod_enabled != 0;
            tg.mod_type = TankGModType::from_u32(mod_type as u32);
            tg.mod_fx = mod_fx.clamp(0.0, 1.0);
            tg.mod_speed = mod_speed.clamp(0.0, 1.0);
            tg.delay_enabled = delay_enabled != 0;
            tg.delay_type = TankGDelayType::from_u32(delay_type as u32);
            tg.delay_mix = delay_mix.clamp(0.0, 1.0);
            tg.delay_time = delay_time.clamp(0.0, 1.0);
            tg.reverb_enabled = reverb_enabled != 0;
            tg.reverb_type = TankGReverbType::from_u32(reverb_type as u32);
            tg.reverb_decay = reverb_decay.clamp(0.0, 1.0);
            tg.reverb_mix = reverb_mix.clamp(0.0, 1.0);
            tg.cab_type = TankGCabType::from_u32(cab_type as u32);
            tg.master_volume = master_volume.clamp(0.0, 1.0);
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeRenderAudio(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    output_buffer: JFloatArray,
    num_frames: jint,
) {
    let frames = (num_frames as usize).min(2048);
    let mut temp = vec![0.0_f32; frames];

    with_handle(ptr, |h| {
        let p = *h.params.lock().unwrap();
        let tg = *h.tank_g.lock().unwrap();
        if let Ok(mut eng) = h.engine.lock() {
            eng.render(&mut temp, &p, &tg);
        }
    });

    let _ = env.set_float_array_region(&output_buffer, 0, &temp);
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeGetScope(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    scope_out: JFloatArray,
) {
    let mut buf = [0.0_f32; SCOPE_SIZE];
    with_handle(ptr, |h| {
        if let Ok(eng) = h.engine.lock() {
            eng.copy_scope(&mut buf);
        }
    });
    let _ = env.set_float_array_region(&scope_out, 0, &buf);
}

#[no_mangle]
pub extern "system" fn Java_com_physiguitar_audio_AudioEngine_nativeGetPickupDiagnostics(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    out_arr: JFloatArray,
) {
    let mut diag = [0.0_f32; 2];
    with_handle(ptr, |h| {
        if let Ok(eng) = h.engine.lock() {
            let (fc, q) = eng.get_pickup_diagnostics();
            diag[0] = fc;
            diag[1] = q;
        }
    });
    let _ = env.set_float_array_region(&out_arr, 0, &diag);
}
