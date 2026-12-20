package com.physiguitar.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val ObsidianBg = Color(0xFF0D0F12)
val StudioSurface = Color(0xFF161A20)
val StudioSurfaceElevated = Color(0xFF1F252E)
val StudioBorder = Color(0xFF2D3542)
val BrassAmber = Color(0xFFE09F3E)
val CopperWarm = Color(0xFFC86D3B)
val SteelText = Color(0xFFE8ECF2)
val MutedSteel = Color(0xFF8C97A8)
val ScopeCyan = Color(0xFF4ECDC4)
val FretwoodDark = Color(0xFF1B1410)
val FretwireSilver = Color(0xFF8D96A3)

private val StudioColorScheme = darkColorScheme(
    primary = BrassAmber,
    secondary = CopperWarm,
    tertiary = ScopeCyan,
    background = ObsidianBg,
    surface = StudioSurface,
    surfaceVariant = StudioSurfaceElevated,
    onPrimary = Color(0xFF15120C),
    onBackground = SteelText,
    onSurface = SteelText,
    onSurfaceVariant = MutedSteel,
    outline = StudioBorder
)

@Composable
fun PhysiGuitarTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = StudioColorScheme,
        content = content
    )
}
