package com.physiguitar.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Tab
import androidx.compose.material3.TabRow
import androidx.compose.material3.TabRowDefaults
import androidx.compose.material3.TabRowDefaults.tabIndicatorOffset
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.physiguitar.audio.AudioEngine
import com.physiguitar.model.ArticulationMode
import com.physiguitar.model.BodyType
import com.physiguitar.model.GuitarState
import com.physiguitar.model.HarmonicMode
import com.physiguitar.model.PickupSelector
import com.physiguitar.model.PickupType
import com.physiguitar.model.TuningPreset
import com.physiguitar.ui.components.FretboardCanvas
import com.physiguitar.ui.components.ParamSlider
import com.physiguitar.ui.components.ScopeCanvas
import com.physiguitar.ui.components.SectionCard
import com.physiguitar.ui.components.SegmentedSelector
import com.physiguitar.ui.components.TankGPedalTab
import com.physiguitar.ui.components.ToggleRow
import com.physiguitar.ui.theme.BrassAmber
import com.physiguitar.ui.theme.MutedSteel
import com.physiguitar.ui.theme.ObsidianBg
import com.physiguitar.ui.theme.SteelText
import com.physiguitar.ui.theme.StudioSurface
import kotlinx.coroutines.delay

@Composable
fun GuitarStudioScreen(audioEngine: AudioEngine) {
    var state by remember { mutableStateOf(GuitarState()) }
    var selectedTab by remember { mutableIntStateOf(0) }
    var scopeSamples by remember { mutableStateOf(FloatArray(256)) }
    var resonanceHz by remember { mutableFloatStateOf(0f) }
    var resonanceQ by remember { mutableFloatStateOf(0f) }

    // Push parameter snapshots to Rust DSP backend whenever UI state changes
    LaunchedEffect(state) {
        audioEngine.syncState(state)
    }

    // Pull oscilloscope & RLC diagnostics at ~30 FPS
    LaunchedEffect(Unit) {
        val buf = FloatArray(256)
        while (true) {
            audioEngine.readScope(buf)
            scopeSamples = buf.copyOf()
            val (fc, q) = audioEngine.readPickupDiagnostics()
            resonanceHz = fc
            resonanceQ = q
            delay(33L)
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(ObsidianBg)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        // Header bar
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column {
                Text(
                    text = "PhysiGuitar",
                    color = SteelText,
                    fontSize = 20.sp,
                    fontWeight = FontWeight.Bold
                )
                Text(
                    text = "Rust Waveguide + RLC Pickup Physics",
                    color = MutedSteel,
                    fontSize = 11.sp,
                    fontFamily = FontFamily.Monospace
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { audioEngine.muteAll() }) {
                    Text("Mute", color = SteelText, fontSize = 12.sp)
                }
                Button(
                    onClick = {
                        // Quick E-major chord strum demo
                        val chord = listOf(0, 2, 2, 1, 0, 0)
                        chord.forEachIndexed { idx, fret ->
                            audioEngine.pluck(idx, fret.toFloat(), 0.78f)
                        }
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = BrassAmber)
                ) {
                    Text("Strum E", color = Color(0xFF15120C), fontSize = 12.sp, fontWeight = FontWeight.Bold)
                }
            }
        }

        // Real-time oscilloscope
        ScopeCanvas(
            samples = scopeSamples,
            resonanceHz = resonanceHz,
            resonanceQ = resonanceQ
        )

        // Interactive 6-string fretboard
        FretboardCanvas(
            slideMode = state.slideMode,
            stringNames = state.tuning.stringNames,
            onPluck = { s, f, v -> audioEngine.pluck(s, f, v) },
            onFretChange = { s, f, slide -> audioEngine.setFret(s, f, slide) },
            onBend = { s, semis -> audioEngine.setBend(s, semis) }
        )

        // Control Tabs
        val tabs = listOf("Articulation", "Pickup Physics", "String & Amp", "Tank-G FX")
        TabRow(
            selectedTabIndex = selectedTab,
            containerColor = StudioSurface,
            contentColor = BrassAmber,
            indicator = { positions ->
                TabRowDefaults.SecondaryIndicator(
                    modifier = Modifier.tabIndicatorOffset(positions[selectedTab]),
                    color = BrassAmber
                )
            }
        ) {
            tabs.forEachIndexed { idx, title ->
                Tab(
                    selected = selectedTab == idx,
                    onClick = { selectedTab = idx },
                    text = {
                        Text(
                            text = title,
                            fontSize = 12.sp,
                            fontWeight = if (selectedTab == idx) FontWeight.Bold else FontWeight.Normal
                        )
                    }
                )
            }
        }

        // Scrollable controls pane
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            when (selectedTab) {
                0 -> ArticulationTab(state) { state = it }
                1 -> PickupPhysicsTab(state) { state = it }
                2 -> StringAndAmpTab(state) { state = it }
                3 -> TankGPedalTab(state) { state = it }
            }
            Spacer(modifier = Modifier.height(12.dp))
        }
    }
}

@Composable
private fun ArticulationTab(state: GuitarState, onUpdate: (GuitarState) -> Unit) {
    SectionCard("Pluck / Attack Mode") {
        SegmentedSelector(
            options = ArticulationMode.entries,
            selected = state.articulation,
            labelOf = { it.label },
            onSelect = { onUpdate(state.copy(articulation = it)) }
        )
        ParamSlider(
            label = "Pick Position (x_p / L)",
            value = state.pickPosition,
            valueText = "${(state.pickPosition * 100).toInt()}%",
            valueRange = 0.05f..0.48f,
            onValueChange = { onUpdate(state.copy(pickPosition = it)) }
        )
        ParamSlider(
            label = "Pick Hardness",
            value = state.pickHardness,
            valueText = "${(state.pickHardness * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(pickHardness = it)) }
        )
        ParamSlider(
            label = "Pick Angle Scrape Noise",
            value = state.pickAngleScrape,
            valueText = "${(state.pickAngleScrape * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(pickAngleScrape = it)) }
        )
    }

    SectionCard("Articulation Toggles") {
        ToggleRow(
            label = "Palm Mute",
            subtitle = "Localized bridge-side high-frequency damping",
            checked = state.palmMute,
            onCheckedChange = { onUpdate(state.copy(palmMute = it)) }
        )
        if (state.palmMute) {
            ParamSlider(
                label = "Palm Mute Pressure",
                value = state.palmMuteAmount,
                valueText = "${(state.palmMuteAmount * 100).toInt()}%",
                onValueChange = { onUpdate(state.copy(palmMuteAmount = it)) }
            )
        }
        ToggleRow(
            label = "Legato (Hammer-On / Pull-Off)",
            subtitle = "Preserves waveguide energy with reduced pick transient",
            checked = state.legatoEnabled,
            onCheckedChange = { onUpdate(state.copy(legatoEnabled = it)) }
        )
        ToggleRow(
            label = "Slide Mode",
            subtitle = "Drag horizontally along a string to glide between frets",
            checked = state.slideMode,
            onCheckedChange = { onUpdate(state.copy(slideMode = it)) }
        )
        Text("Natural / Pinch Harmonics", color = SteelText, fontSize = 12.sp)
        SegmentedSelector(
            options = HarmonicMode.entries,
            selected = state.harmonicMode,
            labelOf = { it.label },
            onSelect = { onUpdate(state.copy(harmonicMode = it)) }
        )
    }

    SectionCard("Vibrato & Fret Buzz") {
        ToggleRow(
            label = "Vibrato LFO",
            subtitle = "Modulates fractional waveguide delay",
            checked = state.vibratoEnabled,
            onCheckedChange = { onUpdate(state.copy(vibratoEnabled = it)) }
        )
        if (state.vibratoEnabled) {
            ParamSlider(
                label = "Vibrato Rate",
                value = state.vibratoRateHz,
                valueText = "${"%.1f".format(state.vibratoRateHz)} Hz",
                valueRange = 1.5f..9.5f,
                onValueChange = { onUpdate(state.copy(vibratoRateHz = it)) }
            )
            ParamSlider(
                label = "Vibrato Depth",
                value = state.vibratoDepthCents,
                valueText = "${state.vibratoDepthCents.toInt()} cents",
                valueRange = 2f..55f,
                onValueChange = { onUpdate(state.copy(vibratoDepthCents = it)) }
            )
        }
        ParamSlider(
            label = "Fret Buzz / Slap Threshold",
            value = state.fretBuzzAmount,
            valueText = "${(state.fretBuzzAmount * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(fretBuzzAmount = it)) }
        )
    }
}

@Composable
private fun PickupPhysicsTab(state: GuitarState, onUpdate: (GuitarState) -> Unit) {
    SectionCard("Wiring & Pickup Topology") {
        SegmentedSelector(
            options = PickupSelector.entries,
            selected = state.pickupSelector,
            labelOf = { it.label },
            onSelect = { onUpdate(state.copy(pickupSelector = it)) }
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text("Neck Coil", color = MutedSteel, fontSize = 11.sp)
                SegmentedSelector(
                    options = PickupType.entries,
                    selected = state.neckType,
                    labelOf = { it.label },
                    onSelect = { onUpdate(state.copy(neckType = it)) }
                )
            }
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text("Bridge Coil", color = MutedSteel, fontSize = 11.sp)
                SegmentedSelector(
                    options = PickupType.entries,
                    selected = state.bridgeType,
                    labelOf = { it.label },
                    onSelect = { onUpdate(state.copy(bridgeType = it)) }
                )
            }
        }
        ToggleRow(
            label = "Coil Split",
            subtitle = "Disables second coil on humbuckers (re-enables hum)",
            checked = state.coilSplit,
            onCheckedChange = { onUpdate(state.copy(coilSplit = it)) }
        )
    }

    SectionCard("Magnetic Aperture & Dipole Flux") {
        ParamSlider(
            label = "Pole-to-String Distance (d)",
            value = state.poleDistanceMm,
            valueText = "${"%.1f".format(state.poleDistanceMm)} mm",
            valueRange = 1.2f..7.5f,
            onValueChange = { onUpdate(state.copy(poleDistanceMm = it)) }
        )
        ParamSlider(
            label = "Pole Aperture Width (w_pu)",
            value = state.apertureWidthMm,
            valueText = "${"%.1f".format(state.apertureWidthMm)} mm",
            valueRange = 3.0f..16.0f,
            onValueChange = { onUpdate(state.copy(apertureWidthMm = it)) }
        )
        ParamSlider(
            label = "Neck Pickup Position (x/L)",
            value = state.neckPos,
            valueText = "${(state.neckPos * 100).toInt()}%",
            valueRange = 0.16f..0.38f,
            onValueChange = { onUpdate(state.copy(neckPos = it)) }
        )
        ParamSlider(
            label = "Bridge Pickup Position (x/L)",
            value = state.bridgePos,
            valueText = "${(state.bridgePos * 100).toInt()}%",
            valueRange = 0.045f..0.14f,
            onValueChange = { onUpdate(state.copy(bridgePos = it)) }
        )
    }

    SectionCard("RLC Resonant Circuit & Pots") {
        ParamSlider(
            label = "Coil Inductance (L)",
            value = state.inductanceH,
            valueText = "${"%.2f".format(state.inductanceH)} H",
            valueRange = 1.5f..10.0f,
            onValueChange = { onUpdate(state.copy(inductanceH = it)) }
        )
        ParamSlider(
            label = "DC Winding Resistance (R)",
            value = state.resistanceOhm,
            valueText = "${"%.1f".format(state.resistanceOhm / 1000f)} kΩ",
            valueRange = 4000f..16000f,
            onValueChange = { onUpdate(state.copy(resistanceOhm = it)) }
        )
        ParamSlider(
            label = "Coil Capacitance (C_coil)",
            value = state.coilCapPf,
            valueText = "${state.coilCapPf.toInt()} pF",
            valueRange = 50f..320f,
            onValueChange = { onUpdate(state.copy(coilCapPf = it)) }
        )
        ParamSlider(
            label = "Cable Capacitance (C_cable)",
            value = state.cableCapPf,
            valueText = "${state.cableCapPf.toInt()} pF",
            valueRange = 100f..1200f,
            onValueChange = { onUpdate(state.copy(cableCapPf = it)) }
        )
        ParamSlider(
            label = "Volume Pot",
            value = state.volumePot,
            valueText = "${(state.volumePot * 10).toInt()}/10",
            onValueChange = { onUpdate(state.copy(volumePot = it)) }
        )
        ParamSlider(
            label = "Tone Pot",
            value = state.tonePot,
            valueText = "${(state.tonePot * 10).toInt()}/10",
            onValueChange = { onUpdate(state.copy(tonePot = it)) }
        )
        ParamSlider(
            label = "Tone Capacitor (C_tone)",
            value = state.toneCapNf,
            valueText = "${state.toneCapNf.toInt()} nF",
            valueRange = 10f..68f,
            onValueChange = { onUpdate(state.copy(toneCapNf = it)) }
        )
        ToggleRow(
            label = "Mains Hum Injection",
            subtitle = "Suppressed automatically by active humbuckers",
            checked = state.mainsHumEnabled,
            onCheckedChange = { onUpdate(state.copy(mainsHumEnabled = it)) }
        )
        if (state.mainsHumEnabled) {
            ToggleRow(
                label = "60 Hz Grid (Off = 50 Hz)",
                checked = state.mainsHum60Hz,
                onCheckedChange = { onUpdate(state.copy(mainsHum60Hz = it)) }
            )
        }
    }
}

@Composable
private fun StringAndAmpTab(state: GuitarState, onUpdate: (GuitarState) -> Unit) {
    SectionCard("Tuning & Scale Length") {
        SegmentedSelector(
            options = TuningPreset.entries,
            selected = state.tuning,
            labelOf = { it.label },
            onSelect = { onUpdate(state.copy(tuning = it)) }
        )
        ParamSlider(
            label = "Scale Length (L)",
            value = state.scaleLengthMm,
            valueText = "${state.scaleLengthMm.toInt()} mm",
            valueRange = 610f..686f,
            onValueChange = { onUpdate(state.copy(scaleLengthMm = it)) }
        )
    }

    SectionCard("String Physics") {
        ParamSlider(
            label = "Stiffness / Inharmonicity (B)",
            value = state.stiffnessB,
            valueText = "${(state.stiffnessB * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(stiffnessB = it)) }
        )
        ParamSlider(
            label = "Damping / Decay",
            value = state.stringDamping,
            valueText = "${(state.stringDamping * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(stringDamping = it)) }
        )
    }

    SectionCard("Body Resonance & Tube Preamp") {
        SegmentedSelector(
            options = BodyType.entries,
            selected = state.bodyType,
            labelOf = { it.label },
            onSelect = { onUpdate(state.copy(bodyType = it)) }
        )
        ParamSlider(
            label = "Tube Preamp Drive",
            value = state.preampDrive,
            valueText = "${(state.preampDrive * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(preampDrive = it)) }
        )
        ParamSlider(
            label = "Presence",
            value = state.presence,
            valueText = "${(state.presence * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(presence = it)) }
        )
        ParamSlider(
            label = "Master Volume",
            value = state.masterVolume,
            valueText = "${(state.masterVolume * 100).toInt()}%",
            onValueChange = { onUpdate(state.copy(masterVolume = it)) }
        )
    }
}
