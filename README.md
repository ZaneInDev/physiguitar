# PhysiGuitar

A physically modeled, mathematically realistic 6-string guitar synthesizer for Android with a **Rust real-time DSP backend** (JNI) and a **Jetpack Compose (Material 3)** studio frontend.

> **Source-only Gradle project**: Build locally using Android Studio or Gradle once `cargo-ndk` is installed for the Rust native library (`libphysiguitar.so`).

## Architecture Overview

```
PhysiGuitar/
├── settings.gradle.kts / build.gradle.kts / gradle.properties
├── rust/                          # Pure-Rust DSP crate (cdylib for Android NDK)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                 # JNI exports + lock-free atomic parameter bank
│       ├── params.rs              # Shared enums & parameter snapshot struct
│       ├── waveguide.rs           # 1D extended digital waveguide guitar string
│       ├── pickup.rs              # Electromagnetic pickup physics & RLC circuit
│       ├── body_amp.rs            # Modal body resonators & tube preamp stage
│       └── engine.rs              # 6-string polyphonic mixer + oscilloscope feed
└── app/                           # Android Jetpack Compose frontend
    ├── build.gradle.kts           # Includes automatic cargo-ndk build task
    └── src/main/java/com/physiguitar/
        ├── MainActivity.kt
        ├── audio/AudioEngine.kt   # JNI bridge + low-latency AudioTrack loop
        ├── model/GuitarState.kt   # Immutable UI state & tuning/pickup presets
        └── ui/
            ├── theme/Theme.kt
            ├── components/        # FretboardCanvas, ScopeCanvas, ControlWidgets
            └── screens/GuitarStudioScreen.kt
```

## Mathematical & Physical Modeling Details

### 1. Extended Digital Waveguide String (`app/src/main/rust/src/waveguide.rs`)
- **Traveling-wave delay line**: Dual forward/backward representation sampled at arbitrary coordinates along scale length $L = 648\text{ mm}$.
- **3rd-order Lagrange fractional delay**: Click-free continuous tuning for pitch bends, slides, and vibrato.
- **Inharmonicity / Stiffness Dispersion**: Cascaded 1st-order allpass dispersion filters shifting upper partials as $f_k \approx k f_0 \sqrt{1 + B k^2}$ based on string gauge stiffness $B$.
- **Frequency-dependent Damping**: 1-pole loop loss filter with $T_{60}$ scaling and dynamic **palm mute** damping.
- **Articulation Excitations**:
  - Pick position comb filter at $x_p / L$.
  - Distinct excitation shapes for **Pick**, **Fingerstyle**, **Thumb**, and **Slap**.
  - **Pick hardness** lowpass and **pick angle** scrape noise transient.
  - **Legato** (hammer-on / pull-off) preserves ongoing waveguide energy with reduced attack transient.
  - **Harmonics** (12th, 7th, 5th, Pinch) apply nodal damping notches so overtones ring cleanly.
  - **Tension modulation** (attack pitch sharpness) proportional to instantaneous wave energy.
  - **Fret buzz / slap** nonlinear asymmetric clipping above the clearance threshold.

### 2. Real Electromagnetic Pickup Physics (`app/src/main/rust/src/pickup.rs`)
- **Finite-Width Aperture Integration**: Averages string displacement across pole aperture width $w_{pu}$ around position $x_{pu} / L$, producing realistic $\text{sinc}$ rolloff on top of the $\sin(\pi n x_{pu}/L)$ position comb.
- **Humbucker & Coil Split**: Humbucker mode sums two coils offset by physical spacing ($\sim 18\text{ mm}$), adding midrange warmth and hum cancellation. Coil split drops to single-coil behavior.
- **Faraday's Law & Dipole Magnetic Flux Nonlinearity**:
  $$\Phi(y) = \frac{1}{(d_{\text{norm}} - s \cdot y)^2} - \frac{1}{d_{\text{norm}}^2}, \qquad V_{\text{emf}}(t) \propto \frac{d\Phi}{dt}$$
  Decreasing pole-to-string distance $d$ (mm) boosts output, introduces realistic even-order harmonic compression, and models **magnetic pull ("stratitis")**.
- **RLC Resonant Circuit (Bilinear Transform)**:
  Models inductance $L$ (H), winding resistance $R$ ($\Omega$), coil + cable capacitance $C_{\text{coil}} + C_{\text{cable}}$ (pF), volume pot loading $R_{\text{vol}}$, and tone pot RC network ($R_{\text{tone}}, C_{\text{tone}}$):
  $$\omega_0 = \frac{1}{\sqrt{L C_{\text{tot}}}}, \qquad Q = \frac{1}{\omega_0 \left(R C_{\text{tot}} + L / R_{\text{load}}\right)}$$
- **5-Way Wiring Matrix**: Neck, Bridge, Parallel, Series, and Out-of-Phase.
- **Mains Hum**: Optional 50 Hz / 60 Hz fundamental + odd harmonics, suppressed when humbucker cancellation is active.

### 3. Body Resonance & Tube Preamp (`app/src/main/rust/src/body_amp.rs`)
- **Solid Body**, **Semi-Hollow**, and **Acoustic** parallel modal biquad body resonators.
- Asymmetric soft-clipping tube preamp saturation with DC blocker and soft peak limiter.

## Build Instructions

### Prerequisites
1. **Android Studio** (Koala / Ladybug or newer) with **Android SDK 35** and **NDK** installed.
2. **Rust toolchain** with Android targets and `cargo-ndk`:
   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
   cargo install cargo-ndk
   ```

### Building the Native Library & App
The Gradle script (`app/build.gradle.kts`) automatically invokes `cargo ndk` via the `buildRustLib` task (set `ANDROID_NDK_HOME` or ensure `sdk.dir` / `ndk.dir` is configured in `local.properties`).

To compile manually if desired:
```bash
cd app/src/main/rust
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o ../jniLibs build --release
```

Then open the root folder in Android Studio and run on a device or emulator:
```bash
./gradlew assembleDebug
```
*(Or open in Android Studio and click **Sync & Run**.)*

### 4. M-VAVE Tank-G Multi-Effects Pedalboard (`app/src/main/rust/src/tank_g.rs`)
Built-in pedalboard mirroring the official M-VAVE Tank-G signal chain and slot numbering so real Tank-G presets map directly:
`Noise Gate -> AMP (9 slots + 3-band EQ) -> MOD (Chorus/Phaser/Tremolo) -> DELAY (Analog/Tape/Dual) -> REVERB (Room/Spring/Cloud) -> IR CAB (Off + 8 factory slots) -> Master`

- **9 Preamp Slots**: 1 `UWE-Twins 335` (Clean), 2 `Archetype_C_W` (Clean), 3 `TH-Mars VM410` (OD), 4 `Friedman 100` (OD), 5 `Brit Plex 50` (OD), 6 `Mars FD Hundred` (Dist), 7 `Pea V 534` (Dist), 8 `Diesel_Hagan_6` (Dist), 9 `EVH 5150 III EL34` (Dist).
- **8 IR Cab Slots (+ Off)**: 0 `IR Off`, 1 `VHT Deliverance 4x12`, 2 `Sperimental 4x12`, 3 `Electrovoice 2x10`, 4 `Mesa Boogie 4x12`, 5 `Fender Champ 1x8`, 6 `Fender Pr Junior 1x10`, 7 `Marshall 1960V30 4x12`, 8 `Diezel V30 4x12`.
- **36 Editable Presets (Banks 1–9 × Slots A–D)** with **LIVE / PRESET** mode switching and four tactile footswitches (`A/REV`, `B/DLY`, `C/MOD`, `D/AMP`).
