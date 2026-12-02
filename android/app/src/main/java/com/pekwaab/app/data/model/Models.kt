package com.pekwaab.app.data.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** `GET /health` response. */
@Serializable
data class Health(
    val status: String = "",
    val version: String = "",
)

/** `kind` of the vehicle profile, see docs/API.md. */
@Serializable
enum class VehicleKind {
    @SerialName("electric")
    ELECTRIC,

    @SerialName("combustion")
    COMBUSTION,

    @SerialName("hybrid")
    HYBRID,
}

fun VehicleKind.displayName(): String = when (this) {
    VehicleKind.ELECTRIC -> "Elétrico"
    VehicleKind.COMBUSTION -> "Combustão"
    VehicleKind.HYBRID -> "Híbrido"
}

/**
 * Vehicle profile (`GET`/`PUT /v1/vehicle`).
 *
 * Nullable fields are optional for the backend, e.g. a combustion car has no battery.
 */
@Serializable
data class VehicleProfile(
    val kind: VehicleKind = VehicleKind.ELECTRIC,
    @SerialName("battery_kwh_usable") val batteryKwhUsable: Double? = null,
    @SerialName("reference_consumption_wh_per_km") val referenceConsumptionWhPerKm: Double? = null,
    @SerialName("fuel_l_per_100km") val fuelLPer100Km: Double? = null,
    @SerialName("tank_liters") val tankLiters: Double? = null,
    @SerialName("mass_kg") val massKg: Double? = null,
    @SerialName("drag_area") val dragArea: Double? = null,
    @SerialName("battery_soc_percent") val batterySocPercent: Double? = null,
)

/** One GPS sample sent to `POST /v1/trips/estimate`. */
@Serializable
data class TripPoint(
    val lat: Double,
    val lon: Double,
    @SerialName("altitude_m") val altitudeM: Double? = null,
    @SerialName("timestamp_ms") val timestampMs: Long,
)

@Serializable
data class TripEstimateRequest(
    val points: List<TripPoint>,
)

@Serializable
data class EnergyBreakdown(
    @SerialName("rolling_wh") val rollingWh: Double = 0.0,
    @SerialName("aero_wh") val aeroWh: Double = 0.0,
    @SerialName("grade_wh") val gradeWh: Double = 0.0,
    @SerialName("aux_wh") val auxWh: Double = 0.0,
)

@Serializable
data class TripEstimate(
    @SerialName("distance_m") val distanceM: Double = 0.0,
    @SerialName("duration_s") val durationS: Double = 0.0,
    @SerialName("average_speed_kmh") val averageSpeedKmh: Double = 0.0,
    @SerialName("energy_wh") val energyWh: Double = 0.0,
    @SerialName("fuel_liters") val fuelLiters: Double? = null,
    val breakdown: EnergyBreakdown = EnergyBreakdown(),
    @SerialName("altitude_gain_m") val altitudeGainM: Double = 0.0,
)

/** Hazard kinds accepted by the backend. There is no `police` kind. */
@Serializable
enum class HazardKind {
    @SerialName("accident")
    ACCIDENT,

    @SerialName("hazard")
    HAZARD,

    @SerialName("pothole")
    POTHOLE,

    @SerialName("road_closure")
    ROAD_CLOSURE,

    @SerialName("construction")
    CONSTRUCTION,

    @SerialName("stopped_vehicle")
    STOPPED_VEHICLE,

    @SerialName("flooding")
    FLOODING,

    @SerialName("debris")
    DEBRIS,

    @SerialName("animal")
    ANIMAL,
}

fun HazardKind.displayName(): String = when (this) {
    HazardKind.ACCIDENT -> "Acidente"
    HazardKind.HAZARD -> "Risco"
    HazardKind.POTHOLE -> "Buraco"
    HazardKind.ROAD_CLOSURE -> "Via fechada"
    HazardKind.CONSTRUCTION -> "Obra"
    HazardKind.STOPPED_VEHICLE -> "Veículo parado"
    HazardKind.FLOODING -> "Alagamento"
    HazardKind.DEBRIS -> "Detrito"
    HazardKind.ANIMAL -> "Animal"
}

@Serializable
data class Hazard(
    val id: String = "",
    val kind: HazardKind = HazardKind.HAZARD,
    val lat: Double = 0.0,
    val lon: Double = 0.0,
    @SerialName("reported_at_ms") val reportedAtMs: Long = 0L,
    @SerialName("expires_at_ms") val expiresAtMs: Long? = null,
    val confidence: Double = 0.0,
    val confirmations: Int = 0,
    val denials: Int = 0,
)

/** `POST /v1/hazards` body. */
@Serializable
data class HazardReportRequest(
    val kind: HazardKind,
    val lat: Double,
    val lon: Double,
    @SerialName("reported_at_ms") val reportedAtMs: Long,
)

/** `POST /v1/hazards/{id}/votes` body. */
@Serializable
data class HazardVoteRequest(
    val vote: String,
)
