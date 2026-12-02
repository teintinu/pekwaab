package com.pekwaab.app.data.api

import com.pekwaab.app.data.model.Obd2TelemetryRequest
import com.pekwaab.app.data.model.VehicleProfile

/**
 * Uploads one OBD-II sample to `POST /v1/obd2/telemetry`.
 *
 * The seam exists so [com.pekwaab.app.data.obd2.TelemetrySync] can be tested with a fake endpoint;
 * the only production implementation is [PekwaabApi].
 */
interface Obd2TelemetryApi {
    /**
     * Applies [telemetry] to the stored vehicle profile and returns the updated profile.
     *
     * Throws [ApiException] with status 404 when no profile is saved, and 400 for an invalid state
     * of charge.
     */
    suspend fun postObd2Telemetry(telemetry: Obd2TelemetryRequest): VehicleProfile?
}
