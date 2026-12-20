package com.physiguitar.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.physiguitar.model.GuitarState
import com.physiguitar.model.TankGAmpType
import com.physiguitar.model.TankGCabType
import com.physiguitar.model.TankGDelayType
import com.physiguitar.model.TankGModType
import com.physiguitar.model.TankGParams
import com.physiguitar.model.TankGReverbType
import com.physiguitar.ui.theme.BrassAmber
import com.physiguitar.ui.theme.CopperWarm
import com.physiguitar.ui.theme.MutedSteel
import com.physiguitar.ui.theme.ScopeCyan
import com.physiguitar.ui.theme.SteelText
import com.physiguitar.ui.theme.StudioBorder
import com.physiguitar.ui.theme.StudioSurfaceElevated

@Composable
fun TankGPedalTab(
    state: GuitarState,
    onUpdate: (GuitarState) -> Unit
) {
    val tg = state.tankG
    val updateTg: (TankGParams) -> Unit = { onUpdate(state.copy(tankG = it)) }
    val activePresetIdx = (state.tankGBank * 4 + state.tankGSlot).coerceIn(0, 35)
    val activePreset = state.tankGPresets[activePresetIdx]

    // Bank / Live-Preset / Footswitch Deck
    SectionCard("Tank-G Pedalboard (${if (state.tankGLiveMode) "LIVE MODE" else "PRESET MODE"})") {
        ToggleRow(
            label = "Enable Tank-G Effects Chain",
            subtitle = "NG → AMP/EQ → MOD → DLY → RVB → IR CAB → MASTER",
            checked = tg.enabled,
            onCheckedChange = { updateTg(tg.copy(enabled = it)) }
        )

        // LED Screen & Bank Controls
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(8.dp))
                .background(Color(0xFF0A0C0F))
                .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                .padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column {
                Text(
                    text = "BANK ${state.tankGBank + 1} · ${"ABCD"[state.tankGSlot]}",
                    color = BrassAmber,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Bold,
                    fontFamily = FontFamily.Monospace
                )
                Text(
                    text = if (state.tankGLiveMode) "Live Knob Edit" else activePreset.name,
                    color = ScopeCyan,
                    fontSize = 11.sp,
                    fontFamily = FontFamily.Monospace
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedButton(
                    onClick = {
                        val b = (state.tankGBank + 8) % 9
                        val p = state.tankGPresets[b * 4 + state.tankGSlot].params
                        onUpdate(state.copy(tankGBank = b, tankG = if (state.tankGLiveMode) state.tankG else p))
                    }
                ) { Text("B-", fontSize = 11.sp, color = SteelText) }

                OutlinedButton(
                    onClick = {
                        val b = (state.tankGBank + 1) % 9
                        val p = state.tankGPresets[b * 4 + state.tankGSlot].params
                        onUpdate(state.copy(tankGBank = b, tankG = if (state.tankGLiveMode) state.tankG else p))
                    }
                ) { Text("B+", fontSize = 11.sp, color = SteelText) }
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Button(
                onClick = { onUpdate(state.copy(tankGLiveMode = !state.tankGLiveMode)) },
                colors = ButtonDefaults.buttonColors(
                    containerColor = if (state.tankGLiveMode) CopperWarm else StudioSurfaceElevated
                ),
                modifier = Modifier.weight(1f)
            ) {
                Text(
                    text = if (state.tankGLiveMode) "Switch to PRESET" else "Switch to LIVE",
                    color = if (state.tankGLiveMode) Color.White else SteelText,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold
                )
            }
            Button(
                onClick = {
                    val updated = state.tankGPresets.toMutableList()
                    updated[activePresetIdx] = updated[activePresetIdx].copy(params = state.tankG)
                    onUpdate(state.copy(tankGPresets = updated))
                },
                colors = ButtonDefaults.buttonColors(containerColor = BrassAmber),
                modifier = Modifier.weight(1f)
            ) {
                Text(
                    text = "Save ${state.tankGBank + 1}${"ABCD"[state.tankGSlot]}",
                    color = Color(0xFF15120C),
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold
                )
            }
        }

        // 4 Physical Footswitches (A/REV, B/DLY, C/MOD, D/AMP)
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            FootswitchButton(
                letter = "A",
                subLabel = if (state.tankGLiveMode) "REV" else "Preset A",
                lit = if (state.tankGLiveMode) tg.reverbEnabled else state.tankGSlot == 0,
                ledColor = Color(0xFF4ECDC4),
                onClick = {
                    if (state.tankGLiveMode) {
                        updateTg(tg.copy(reverbEnabled = !tg.reverbEnabled))
                    } else {
                        val p = state.tankGPresets[state.tankGBank * 4 + 0].params
                        onUpdate(state.copy(tankGSlot = 0, tankG = p))
                    }
                },
                modifier = Modifier.weight(1f)
            )
            FootswitchButton(
                letter = "B",
                subLabel = if (state.tankGLiveMode) "DLY" else "Preset B",
                lit = if (state.tankGLiveMode) tg.delayEnabled else state.tankGSlot == 1,
                ledColor = Color(0xFFE09F3E),
                onClick = {
                    if (state.tankGLiveMode) {
                        updateTg(tg.copy(delayEnabled = !tg.delayEnabled))
                    } else {
                        val p = state.tankGPresets[state.tankGBank * 4 + 1].params
                        onUpdate(state.copy(tankGSlot = 1, tankG = p))
                    }
                },
                modifier = Modifier.weight(1f)
            )
            FootswitchButton(
                letter = "C",
                subLabel = if (state.tankGLiveMode) "MOD" else "Preset C",
                lit = if (state.tankGLiveMode) tg.modEnabled else state.tankGSlot == 2,
                ledColor = Color(0xFFA78BFA),
                onClick = {
                    if (state.tankGLiveMode) {
                        updateTg(tg.copy(modEnabled = !tg.modEnabled))
                    } else {
                        val p = state.tankGPresets[state.tankGBank * 4 + 2].params
                        onUpdate(state.copy(tankGSlot = 2, tankG = p))
                    }
                },
                modifier = Modifier.weight(1f)
            )
            FootswitchButton(
                letter = "D",
                subLabel = if (state.tankGLiveMode) "AMP" else "Preset D",
                lit = if (state.tankGLiveMode) tg.ampEnabled else state.tankGSlot == 3,
                ledColor = Color(0xFFEF6C57),
                onClick = {
                    if (state.tankGLiveMode) {
                        updateTg(tg.copy(ampEnabled = !tg.ampEnabled))
                    } else {
                        val p = state.tankGPresets[state.tankGBank * 4 + 3].params
                        onUpdate(state.copy(tankGSlot = 3, tankG = p))
                    }
                },
                modifier = Modifier.weight(1f)
            )
        }
    }

    // 1. Noise Gate
    SectionCard("1 · Noise Gate") {
        ParamSlider(
            label = "Gate Threshold",
            value = tg.noiseGateThreshold,
            valueText = if (tg.noiseGateThreshold <= 0.01f) "OFF" else "${(tg.noiseGateThreshold * 100).toInt()}%",
            onValueChange = { updateTg(tg.copy(noiseGateThreshold = it)) }
        )
    }

    // 2. AMP Module (9 Preamps + 3-Band EQ)
    SectionCard("2 · AMP Module (${tg.ampType.slot}/9 · ${tg.ampType.category})") {
        ToggleRow(
            label = "AMP Active",
            subtitle = tg.ampType.label,
            checked = tg.ampEnabled,
            onCheckedChange = { updateTg(tg.copy(ampEnabled = it)) }
        )
        ParamSlider(
            label = "TYPE Slot (1–9)",
            value = tg.ampType.ordinal.toFloat(),
            valueText = "${tg.ampType.slot}: ${tg.ampType.label}",
            valueRange = 0f..8f,
            onValueChange = {
                val idx = it.toInt().coerceIn(0, 8)
                updateTg(tg.copy(ampType = TankGAmpType.entries[idx]))
            }
        )
        ParamSlider("GAIN", tg.ampGain, "${(tg.ampGain * 100).toInt()}%") { updateTg(tg.copy(ampGain = it)) }
        ParamSlider("TREBLE", tg.ampTreble, "${(tg.ampTreble * 100).toInt()}%") { updateTg(tg.copy(ampTreble = it)) }
        ParamSlider("MIDDLE", tg.ampMiddle, "${(tg.ampMiddle * 100).toInt()}%") { updateTg(tg.copy(ampMiddle = it)) }
        ParamSlider("BASS", tg.ampBass, "${(tg.ampBass * 100).toInt()}%") { updateTg(tg.copy(ampBass = it)) }
        ParamSlider("VOLUME", tg.ampVolume, "${(tg.ampVolume * 100).toInt()}%") { updateTg(tg.copy(ampVolume = it)) }
    }

    // 3. MOD Module
    SectionCard("3 · MOD Module") {
        ToggleRow(
            label = "MOD Active",
            checked = tg.modEnabled,
            onCheckedChange = { updateTg(tg.copy(modEnabled = it)) }
        )
        SegmentedSelector(
            options = TankGModType.entries,
            selected = tg.modType,
            labelOf = { it.label },
            onSelect = { updateTg(tg.copy(modType = it)) }
        )
        ParamSlider("MOD FX (Mix / Depth)", tg.modFx, "${(tg.modFx * 100).toInt()}%") { updateTg(tg.copy(modFx = it)) }
        ParamSlider("MOD SPEED", tg.modSpeed, "${(tg.modSpeed * 100).toInt()}%") { updateTg(tg.copy(modSpeed = it)) }
    }

    // 4. DELAY Module
    SectionCard("4 · DELAY Module") {
        ToggleRow(
            label = "DELAY Active",
            checked = tg.delayEnabled,
            onCheckedChange = { updateTg(tg.copy(delayEnabled = it)) }
        )
        SegmentedSelector(
            options = TankGDelayType.entries,
            selected = tg.delayType,
            labelOf = { it.label },
            onSelect = { updateTg(tg.copy(delayType = it)) }
        )
        ParamSlider("DLY MIX", tg.delayMix, "${(tg.delayMix * 100).toInt()}%") { updateTg(tg.copy(delayMix = it)) }
        ParamSlider("DLY TIME / FB", tg.delayTime, "${(80 + tg.delayTime * 720).toInt()} ms") { updateTg(tg.copy(delayTime = it)) }
    }

    // 5. REVERB Module
    SectionCard("5 · REVERB Module") {
        ToggleRow(
            label = "REVERB Active",
            checked = tg.reverbEnabled,
            onCheckedChange = { updateTg(tg.copy(reverbEnabled = it)) }
        )
        SegmentedSelector(
            options = TankGReverbType.entries,
            selected = tg.reverbType,
            labelOf = { it.label },
            onSelect = { updateTg(tg.copy(reverbType = it)) }
        )
        ParamSlider("RVB DECAY", tg.reverbDecay, "${(tg.reverbDecay * 100).toInt()}%") { updateTg(tg.copy(reverbDecay = it)) }
        ParamSlider("RVB MIX", tg.reverbMix, "${(tg.reverbMix * 100).toInt()}%") { updateTg(tg.copy(reverbMix = it)) }
    }

    // 6. IR CAB Module + Master
    SectionCard("6 · IR CAB & Master Output") {
        ParamSlider(
            label = "IR CAB Slot (0=Off, 1–8)",
            value = tg.cabType.ordinal.toFloat(),
            valueText = "${tg.cabType.slot}: ${tg.cabType.label}",
            valueRange = 0f..8f,
            onValueChange = {
                val idx = it.toInt().coerceIn(0, 8)
                updateTg(tg.copy(cabType = TankGCabType.entries[idx]))
            }
        )
        ParamSlider(
            label = "MASTER Output",
            value = tg.masterVolume,
            valueText = "${(tg.masterVolume * 100).toInt()}%",
            onValueChange = { updateTg(tg.copy(masterVolume = it)) }
        )
    }
}

@Composable
private fun FootswitchButton(
    letter: String,
    subLabel: String,
    lit: Boolean,
    ledColor: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(10.dp))
            .background(if (lit) StudioSurfaceElevated else Color(0xFF12151A))
            .border(1.dp, if (lit) ledColor else StudioBorder, RoundedCornerShape(10.dp))
            .clickable { onClick() }
            .padding(vertical = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Box(
            modifier = Modifier
                .size(10.dp)
                .clip(CircleShape)
                .background(if (lit) ledColor else Color(0xFF2B313B))
        )
        Text(
            text = letter,
            color = SteelText,
            fontSize = 15.sp,
            fontWeight = FontWeight.Bold,
            fontFamily = FontFamily.Monospace
        )
        Text(
            text = subLabel,
            color = if (lit) ledColor else MutedSteel,
            fontSize = 9.sp,
            fontFamily = FontFamily.Monospace
        )
    }
}
