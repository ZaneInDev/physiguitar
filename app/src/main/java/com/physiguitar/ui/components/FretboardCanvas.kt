package com.physiguitar.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import com.physiguitar.ui.theme.BrassAmber
import com.physiguitar.ui.theme.FretwireSilver
import com.physiguitar.ui.theme.FretwoodDark
import com.physiguitar.ui.theme.StudioBorder
import kotlin.math.abs

/**
 * Interactive 6-string fretboard:
 * - Tap a fret to pluck with velocity derived from touch position
 * - Drag vertically to pitch-bend the active string
 * - Drag horizontally to slide across frets
 */
@Composable
fun FretboardCanvas(
    slideMode: Boolean,
    stringNames: List<String>,
    onPluck: (stringIdx: Int, fret: Float, velocity: Float) -> Unit,
    onFretChange: (stringIdx: Int, fret: Float, slide: Boolean) -> Unit,
    onBend: (stringIdx: Int, semitones: Float) -> Unit,
    modifier: Modifier = Modifier
) {
    val numFrets = 12
    val inlayFrets = setOf(3, 5, 7, 9, 12)
    var activeString by remember { mutableIntStateOf(-1) }
    var activeFret by remember { mutableFloatStateOf(-1f) }

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(216.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(
                Brush.verticalGradient(
                    colors = listOf(Color(0xFF231A14), FretwoodDark, Color(0xFF140F0C))
                )
            )
            .border(1.dp, StudioBorder, RoundedCornerShape(14.dp))
    ) {
        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .pointerInput(slideMode) {
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        val strH = size.height / 6f
                        val fretW = size.width / (numFrets + 1f)

                        // Top string = high E (index 5), bottom string = low E (index 0)
                        val strIdx = (5 - (down.position.y / strH).toInt()).coerceIn(0, 5)
                        val fretIdx = (down.position.x / fretW).toInt().coerceIn(0, numFrets)

                        activeString = strIdx
                        activeFret = fretIdx.toFloat()
                        val startY = down.position.y

                        onPluck(strIdx, fretIdx.toFloat(), 0.88f)

                        var lastStr = strIdx
                        var lastFret = fretIdx
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) {
                                onBend(lastStr, 0f)
                                activeString = -1
                                activeFret = -1f
                                break
                            }

                            val curX = change.position.x.coerceIn(0f, size.width.toFloat())
                            val curY = change.position.y.coerceIn(0f, size.height.toFloat())
                            val curFret = (curX / fretW).toInt().coerceIn(0, numFrets)
                            val curStr = (5 - (curY / strH).toInt()).coerceIn(0, 5)

                            if (slideMode && curFret != lastFret) {
                                lastFret = curFret
                                activeFret = curFret.toFloat()
                                onFretChange(lastStr, curFret.toFloat(), true)
                            } else if (!slideMode && curStr != lastStr && abs(curY - startY) < strH * 2.2f) {
                                // Strum across adjacent strings
                                lastStr = curStr
                                lastFret = curFret
                                activeString = curStr
                                activeFret = curFret.toFloat()
                                onPluck(curStr, curFret.toFloat(), 0.82f)
                            } else {
                                // Vertical drag bends the current string up to +/- 2 semitones
                                val bendSemis = ((startY - curY) / (strH * 1.4f)).coerceIn(-1.5f, 2.5f)
                                onBend(lastStr, bendSemis)
                            }
                            change.consume()
                        }
                    }
                }
        ) {
            val w = size.width
            val h = size.height
            val strH = h / 6f
            val fretW = w / (numFrets + 1f)

            // Draw nut (between open column 0 and fret 1)
            drawLine(
                color = Color(0xFFE7DEC8),
                start = Offset(fretW, 0f),
                end = Offset(fretW, h),
                strokeWidth = 5.dp.toPx()
            )

            // Draw fret wires & pearloid inlay markers
            for (f in 1..numFrets) {
                val x = (f + 1) * fretW
                drawLine(
                    color = FretwireSilver.copy(alpha = 0.72f),
                    start = Offset(x, 0f),
                    end = Offset(x, h),
                    strokeWidth = 2.dp.toPx()
                )
                if (f in inlayFrets) {
                    val cx = x - fretW / 2f
                    if (f == 12) {
                        drawCircle(Color(0xFFD9CFB5).copy(alpha = 0.45f), 5.dp.toPx(), Offset(cx, h * 0.30f))
                        drawCircle(Color(0xFFD9CFB5).copy(alpha = 0.45f), 5.dp.toPx(), Offset(cx, h * 0.70f))
                    } else {
                        drawCircle(Color(0xFFD9CFB5).copy(alpha = 0.45f), 5.dp.toPx(), Offset(cx, h * 0.5f))
                    }
                }
            }

            // Draw 6 strings (thicker wound bass strings on bottom)
            for (s in 0..5) {
                val y = (5 - s) * strH + strH / 2f
                val isWound = s < 3
                val thickness = (1.1f + (5 - s) * 0.48f).dp.toPx()
                val baseColor = if (s == activeString) {
                    BrassAmber
                } else if (isWound) {
                    Color(0xFFC6A77D)
                } else {
                    Color(0xFFDCE2EA)
                }
                drawLine(
                    color = baseColor,
                    start = Offset(0f, y),
                    end = Offset(w, y),
                    strokeWidth = thickness
                )

                // Active fret indicator dot
                if (s == activeString && activeFret >= 0f) {
                    val dotX = activeFret * fretW + fretW / 2f
                    drawCircle(
                        color = BrassAmber.copy(alpha = 0.9f),
                        radius = 10.dp.toPx(),
                        center = Offset(dotX, y)
                    )
                }
            }
        }
    }
}
