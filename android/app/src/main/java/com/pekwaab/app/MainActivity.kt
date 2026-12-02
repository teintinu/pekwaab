package com.pekwaab.app

import android.content.Context
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.CompositionLocalProvider
import com.pekwaab.app.i18n.AppLocale
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.PekwaabRoot
import com.pekwaab.app.ui.theme.PekwaabTheme

class MainActivity : ComponentActivity() {

    /** Applies the in-app language on API levels below 33, where the platform does not. */
    override fun attachBaseContext(newBase: Context) {
        super.attachBaseContext(AppLocale.wrap(newBase))
    }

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
