package com.pekwaab.app.car

import android.content.Intent
import androidx.car.app.Screen
import androidx.car.app.Session

/** One car session per connection; the placeholder screen lives until the host disconnects. */
class PekwaabCarSession : Session() {

    override fun onCreateScreen(intent: Intent): Screen = PekwaabCarScreen(carContext)
}
