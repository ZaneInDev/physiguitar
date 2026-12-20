package com.physiguitar.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.physiguitar.ui.theme.BrassAmber
import com.physiguitar.ui.theme.MutedSteel
import com.physiguitar.ui.theme.ScopeCyan
import com.physiguitar.ui.theme.StudioBorder
import com.physiguitar.ui.theme.StudioSurface

@Composable
fun ScopeCanvas(
    samples: FloatArray,
    resonanceHz: Float,
    resonanceQ: Float,
    modifier: Modifier = Modifier
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(StudioSurface)
            .border(1.dp, StudioBorder, RoundedCornerShape(12.dp))
            .padding(horizontal = 12.dp, vertical = 8.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = "OUTPUT WAVEFORM",
                color = MutedSteel,
                fontSize = 10.sp,
                fontFamily = FontFamily.Monospace
            )
            Text(
                text = "RLC f0: ${resonanceHz.toInt()} Hz  |  Q: ${"%.2f".format(resonanceQ)}",
                color = BrassAmber,
                fontSize = 10.sp,
                fontFamily = FontFamily.Monospace
            )
        }

        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .height(64.dp)
                .padding(top = 6.dp)
        ) {
            val midY = size.height / 2f
            drawLine(
                color = StudioBorder,
                start = Offset(0f, midY),
                end = Offset(size.width, midY),
                strokeWidth = 1f
            )

            if (samples.isEmpty()) return@Canvas
            val path = Path()
            val stepX = size.width / (samples.size - 1).coerceAtLeast(1)

            for (i in samples.indices) {
                val x = i * stepX
                val y = (midY - samples[i].coerceIn(-1f, 1f) * (size.height * 0.44f))
                if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
            }

            drawPath(
                path = path,
                color = ScopeCyan,
                style = Stroke(width = 2.dp.toPx())
            )
        }
    }
}
