package com.physiguitar.model

enum class ArticulationMode(val label: String) {
    Pick("Pick"),
    Fingerstyle("Finger"),
    Thumb("Thumb"),
    Slap("Slap")
}

enum class HarmonicMode(val label: String) {
    Off("Off"),
    Octave12("12th"),
    Fifth7("7th"),
    DoubleOctave5("5th"),
    Pinch("Pinch")
}

enum class PickupSelector(val label: String) {
    Neck("Neck"),
    BothParallel("N+B Par"),
    Bridge("Bridge"),
    BothSeries("N+B Ser"),
    BothOutOfPhase("OoP")
}

enum class PickupType(val label: String) {
    SingleCoil("Single"),
    Humbucker("Humbucker")
}

enum class BodyType(val label: String) {
    Solid("Solid"),
    SemiHollow("Semi-H"),
    Acoustic("Acoustic")
}

// ==============================================================================
// M-VAVE Tank-G Exact Modules & Factory Slots
// ==============================================================================
enum class TankGAmpType(val slot: Int, val label: String, val category: String) {
    UweTwins335(1, "UWE-Twins 335", "Clean"),
    ArchetypeCW(2, "Archetype_C_W", "Clean"),
    ThMarsVm410(3, "TH-Mars VM410", "Overdrive"),
    Friedman100(4, "Friedman 100", "Overdrive"),
    BritPlex50(5, "Brit Plex 50", "Overdrive"),
    MarsFdHundred(6, "Mars FD Hundred", "Dist"),
    PeaV534(7, "Pea V 534", "Dist"),
    DieselHagan6(8, "Diesel_Hagan_6", "Dist"),
    Evh5150III(9, "EVH 5150 III EL34", "Dist")
}

enum class TankGModType(val label: String) {
    Chorus("Chorus"),
    Phaser("Phaser"),
    Tremolo("Tremolo")
}

enum class TankGDelayType(val label: String) {
    Analog("Analog"),
    Tape("Tape"),
    Dual("Dual")
}

enum class TankGReverbType(val label: String) {
    Room("Room"),
    Spring("Spring"),
    Cloud("Cloud")
}

enum class TankGCabType(val slot: Int, val label: String) {
    Off(0, "IR Off"),
    VhtDeliverance4x12(1, "VHT Deliverance 4x12"),
    Sperimental4x12(2, "Sperimental 4x12"),
    Electrovoice2x10(3, "Electrovoice 2x10"),
    MesaBoogie4x12(4, "Mesa Boogie 4x12"),
    FenderChamp1x8(5, "Fender Champ 1x8"),
    FenderPrJunior1x10(6, "Fender Pr Junior 1x10"),
    Marshall1960V30(7, "Marshall 1960V30 4x12"),
    DiezelV30(8, "Diezel V30 4x12")
}

data class TankGParams(
    val enabled: Boolean = true,
    val noiseGateThreshold: Float = 0.08f,

    val ampEnabled: Boolean = true,
    val ampType: TankGAmpType = TankGAmpType.UweTwins335,
    val ampGain: Float = 0.35f,
    val ampTreble: Float = 0.55f,
    val ampMiddle: Float = 0.50f,
    val ampBass: Float = 0.52f,
    val ampVolume: Float = 0.72f,

    val modEnabled: Boolean = false,
    val modType: TankGModType = TankGModType.Chorus,
    val modFx: Float = 0.40f,
    val modSpeed: Float = 0.35f,

    val delayEnabled: Boolean = false,
    val delayType: TankGDelayType = TankGDelayType.Analog,
    val delayMix: Float = 0.28f,
    val delayTime: Float = 0.42f,

    val reverbEnabled: Boolean = true,
    val reverbType: TankGReverbType = TankGReverbType.Room,
    val reverbDecay: Float = 0.38f,
    val reverbMix: Float = 0.24f,

    val cabType: TankGCabType = TankGCabType.MesaBoogie4x12,
    val masterVolume: Float = 0.85f
)

data class TankGPreset(
    val name: String,
    val params: TankGParams
)

/**
 * Generates all 36 editable Tank-G preset slots (Banks 1-9 x Slots A-D),
 * pre-populated with realistic starter tones matching common Tank-G patches.
 */
fun createDefaultTankGPresets(): List<TankGPreset> {
    val starter = listOf(
        // Bank 1
        TankGPreset("1A Clean Twins", TankGParams(ampType = TankGAmpType.UweTwins335, ampGain = 0.25f, reverbEnabled = true, reverbType = TankGReverbType.Room, reverbMix = 0.22f, cabType = TankGCabType.Electrovoice2x10)),
        TankGPreset("1B Warm Chorus", TankGParams(ampType = TankGAmpType.ArchetypeCW, ampGain = 0.32f, modEnabled = true, modType = TankGModType.Chorus, modFx = 0.48f, modSpeed = 0.30f, reverbEnabled = true, reverbType = TankGReverbType.Cloud, reverbMix = 0.32f, cabType = TankGCabType.FenderPrJunior1x10)),
        TankGPreset("1C Crunch Plexi", TankGParams(ampType = TankGAmpType.BritPlex50, ampGain = 0.58f, delayEnabled = true, delayType = TankGDelayType.Tape, delayMix = 0.22f, delayTime = 0.36f, cabType = TankGCabType.Marshall1960V30)),
        TankGPreset("1D 5150 Lead", TankGParams(noiseGateThreshold = 0.28f, ampType = TankGAmpType.Evh5150III, ampGain = 0.82f, ampMiddle = 0.42f, delayEnabled = true, delayType = TankGDelayType.Dual, delayMix = 0.30f, delayTime = 0.48f, cabType = TankGCabType.DiezelV30)),
        // Bank 2
        TankGPreset("2A Surf Spring", TankGParams(ampType = TankGAmpType.UweTwins335, ampGain = 0.28f, modEnabled = true, modType = TankGModType.Tremolo, modFx = 0.55f, modSpeed = 0.45f, reverbEnabled = true, reverbType = TankGReverbType.Spring, reverbDecay = 0.62f, reverbMix = 0.48f, cabType = TankGCabType.FenderChamp1x8)),
        TankGPreset("2B Friedman Rock", TankGParams(noiseGateThreshold = 0.16f, ampType = TankGAmpType.Friedman100, ampGain = 0.68f, ampTreble = 0.62f, delayEnabled = true, delayType = TankGDelayType.Analog, delayMix = 0.20f, cabType = TankGCabType.MesaBoogie4x12)),
        TankGPreset("2C Ambient Cloud", TankGParams(ampType = TankGAmpType.ArchetypeCW, ampGain = 0.30f, modEnabled = true, modType = TankGModType.Phaser, modFx = 0.45f, delayEnabled = true, delayType = TankGDelayType.Tape, delayMix = 0.45f, delayTime = 0.62f, reverbEnabled = true, reverbType = TankGReverbType.Cloud, reverbDecay = 0.85f, reverbMix = 0.62f, cabType = TankGCabType.Sperimental4x12)),
        TankGPreset("2D Diesel Chug", TankGParams(noiseGateThreshold = 0.36f, ampType = TankGAmpType.DieselHagan6, ampGain = 0.88f, ampBass = 0.65f, ampMiddle = 0.38f, ampTreble = 0.66f, reverbEnabled = false, cabType = TankGCabType.VhtDeliverance4x12))
    )

    return List(36) { idx ->
        if (idx < starter.size) {
            starter[idx]
        } else {
            val bank = idx / 4 + 1
            val slot = "ABCD"[idx % 4]
            val amp = TankGAmpType.entries[idx % TankGAmpType.entries.size]
            val cab = TankGCabType.entries[1 + (idx % 8)]
            TankGPreset("$bank$slot ${amp.label.take(10)}", TankGParams(ampType = amp, cabType = cab))
        }
    }
}

enum class TuningPreset(val label: String, val stringNames: List<String>, val freqs: FloatArray) {
    Standard(
        "Standard",
        listOf("E2", "A2", "D3", "G3", "B3", "E4"),
        floatArrayOf(82.4069f, 110.0f, 146.8324f, 195.9977f, 246.9417f, 329.6276f)
    ),
    DropD(
        "Drop D",
        listOf("D2", "A2", "D3", "G3", "B3", "E4"),
        floatArrayOf(73.4162f, 110.0f, 146.8324f, 195.9977f, 246.9417f, 329.6276f)
    ),
    EbStandard(
        "Eb Std",
        listOf("Eb2", "Ab2", "Db3", "Gb3", "Bb3", "Eb4"),
        floatArrayOf(77.7817f, 103.8262f, 138.5913f, 184.9972f, 233.0819f, 311.1270f)
    ),
    DADGAD(
        "DADGAD",
        listOf("D2", "A2", "D3", "G3", "A3", "D4"),
        floatArrayOf(73.4162f, 110.0f, 146.8324f, 195.9977f, 220.0f, 293.6648f)
    ),
    OpenG(
        "Open G",
        listOf("D2", "G2", "D3", "G3", "B3", "D4"),
        floatArrayOf(73.4162f, 97.9989f, 146.8324f, 195.9977f, 246.9417f, 293.6648f)
    )
}

data class GuitarState(
    // Articulation
    val articulation: ArticulationMode = ArticulationMode.Pick,
    val palmMute: Boolean = false,
    val palmMuteAmount: Float = 0.65f,
    val legatoEnabled: Boolean = false,
    val slideMode: Boolean = false,
    val harmonicMode: HarmonicMode = HarmonicMode.Off,
    val vibratoEnabled: Boolean = false,
    val vibratoRateHz: Float = 5.5f,
    val vibratoDepthCents: Float = 18f,
    val pickPosition: Float = 0.14f,
    val pickHardness: Float = 0.68f,
    val pickAngleScrape: Float = 0.25f,
    val fretBuzzAmount: Float = 0.15f,

    // String & tuning
    val tuning: TuningPreset = TuningPreset.Standard,
    val stringDamping: Float = 0.28f,
    val stiffnessB: Float = 0.22f,
    val scaleLengthMm: Float = 648f,

    // Pickup Physics
    val pickupSelector: PickupSelector = PickupSelector.Neck,
    val neckType: PickupType = PickupType.SingleCoil,
    val bridgeType: PickupType = PickupType.Humbucker,
    val coilSplit: Boolean = false,
    val neckPos: Float = 0.245f,
    val bridgePos: Float = 0.068f,
    val poleDistanceMm: Float = 3.0f,
    val apertureWidthMm: Float = 6.5f,
    val inductanceH: Float = 3.2f,
    val resistanceOhm: Float = 6400f,
    val coilCapPf: Float = 120f,
    val cableCapPf: Float = 450f,
    val volumePot: Float = 1.0f,
    val tonePot: Float = 0.85f,
    val toneCapNf: Float = 22f,
    val mainsHumEnabled: Boolean = false,
    val mainsHum60Hz: Boolean = true,

    // Body & Preamp
    val bodyType: BodyType = BodyType.Solid,
    val preampDrive: Float = 0.22f,
    val presence: Float = 0.55f,
    val masterVolume: Float = 0.8f,

    // Tank-G Pedalboard Effects
    val tankG: TankGParams = TankGParams(),
    val tankGLiveMode: Boolean = false,
    val tankGBank: Int = 0,          // 0..8 -> Banks 1..9
    val tankGSlot: Int = 0,          // 0..3 -> Slots A..D
    val tankGPresets: List<TankGPreset> = createDefaultTankGPresets()
)
