package com.pekwaab.app.car

import androidx.car.app.CarAppService
import androidx.car.app.Session
import androidx.car.app.validation.HostValidator

/**
 * Android Auto entry point, declared as a navigation-category [CarAppService] in the manifest.
 */
class PekwaabCarAppService : CarAppService() {

    override fun createHostValidator(): HostValidator =
        // v0.0.1 is not published yet, so any host (Desktop Head Unit, emulator, car) may connect.
        // Replace with HostValidator.Builder(...).addAllowedHosts(...) before a Play Store release.
        HostValidator.ALLOW_ALL_HOSTS_VALIDATOR

    override fun onCreateSession(): Session = PekwaabCarSession()
}
