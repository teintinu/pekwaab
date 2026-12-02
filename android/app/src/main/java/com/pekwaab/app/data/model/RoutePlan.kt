package com.pekwaab.app.data.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/**
 * The last planned route together with everything the UI and the car screen show for it.
 *
 * It is persisted as one JSON document in Room (`cached_route_plan`), so the API models stay the
 * single source of truth and the plan can be read back without connectivity.
 */
@Serializable
data class RoutePlan(
    val route: Route = Route(),
    val estimate: TripEstimate? = null,
    val charging: ChargingPlan? = null,
    /** What to call the destination in the car summary: a place name, or "lat, lon". */
    @SerialName("destination_label") val destinationLabel: String = "",
    @SerialName("origin_lat") val originLat: Double = 0.0,
    @SerialName("origin_lon") val originLon: Double = 0.0,
    @SerialName("destination_lat") val destinationLat: Double = 0.0,
    @SerialName("destination_lon") val destinationLon: Double = 0.0,
    @SerialName("saved_at_ms") val savedAtMs: Long = 0L,
) {
    /** Number of charging stops the domain planned; zero for combustion cars or short trips. */
    val chargingStopCount: Int
        get() = charging?.stops?.size ?: 0
}
