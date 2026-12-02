package com.pekwaab.app.ui

import androidx.compose.runtime.staticCompositionLocalOf
import com.pekwaab.app.AppContainer

/** Provides the shared repositories to the Compose screens. */
val LocalPekwaab = staticCompositionLocalOf<AppContainer> {
    error("AppContainer was not provided")
}
