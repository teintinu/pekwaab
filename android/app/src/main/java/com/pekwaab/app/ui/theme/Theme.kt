package com.pekwaab.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

private val PekwaabGreen = Color(0xFF2E7D32)
private val PekwaabGreenDark = Color(0xFF1B5E20)
private val PekwaabAmber = Color(0xFFF9A825)
private val PekwaabSand = Color(0xFFF6F3EA)

private val LightColors = lightColorScheme(
    primary = PekwaabGreen,
    onPrimary = Color.White,
    secondary = PekwaabAmber,
    onSecondary = Color.Black,
    background = PekwaabSand,
    surface = Color.White,
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFF81C784),
    onPrimary = Color.Black,
    secondary = PekwaabAmber,
    onSecondary = Color.Black,
    background = Color(0xFF121212),
    surface = Color(0xFF1E1E1E),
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
