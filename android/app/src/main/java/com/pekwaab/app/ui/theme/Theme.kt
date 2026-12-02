package com.pekwaab.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

private val BrandForest = Color(0xFF1B4D3E)
private val BrandForestDark = Color(0xFF113329)
private val BrandForestLight = Color(0xFF3D997D)
private val BrandTerracotta = Color(0xFFC86D44)
private val BrandTerracottaLight = Color(0xFFE07D52)
private val BrandSand = Color(0xFFF4F2EC)
private val BrandSubtle = Color(0xFFE3ECE8)
private val BrandLine = Color(0xFFDCD8CE)
private val BrandInk = Color(0xFF182420)
private val BrandMuted = Color(0xFF5A6662)
private val BrandNight = Color(0xFF0F1715)
private val BrandNightSurface = Color(0xFF182421)
private val BrandNightSubtle = Color(0xFF1F332D)
private val BrandNightLine = Color(0xFF263833)

private val LightColors = lightColorScheme(
    primary = BrandForest,
    onPrimary = Color.White,
    primaryContainer = BrandSubtle,
    onPrimaryContainer = BrandForestDark,
    secondary = BrandTerracotta,
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFF7EAE3),
    onSecondaryContainer = Color(0xFF332018),
    background = BrandSand,
    onBackground = BrandInk,
    surface = Color.White,
    onSurface = BrandInk,
    surfaceVariant = BrandSubtle,
    onSurfaceVariant = BrandMuted,
    outline = BrandLine,
    error = Color(0xFFC23B3B),
)

private val DarkColors = darkColorScheme(
    primary = BrandForestLight,
    onPrimary = Color(0xFF0B1412),
    primaryContainer = BrandNightSubtle,
    onPrimaryContainer = Color(0xFFF4F2EC),
    secondary = BrandTerracottaLight,
    onSecondary = Color(0xFF0B1412),
    secondaryContainer = Color(0xFF332018),
    onSecondaryContainer = Color(0xFFF7EAE3),
    background = BrandNight,
    onBackground = Color(0xFFF4F2EC),
    surface = BrandNightSurface,
    onSurface = Color(0xFFF4F2EC),
    surfaceVariant = BrandNightSubtle,
    onSurfaceVariant = Color(0xFF9AA8A3),
    outline = BrandNightLine,
    error = Color(0xFFE05555),
)

@Composable
fun PekwaabTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    MaterialTheme(
        colorScheme = if (darkTheme) DarkColors else LightColors,
        content = content,
    )
}
