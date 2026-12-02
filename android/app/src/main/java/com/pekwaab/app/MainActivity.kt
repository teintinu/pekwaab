package com.pekwaab.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.CompositionLocalProvider
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.PekwaabRoot
import com.pekwaab.app.ui.theme.PekwaabTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val container = (application as PekwaabApplication).container
        setContent {
            CompositionLocalProvider(LocalPekwaab provides container) {
                PekwaabTheme {
                    PekwaabRoot()
                }
            }
        }
    }
}
