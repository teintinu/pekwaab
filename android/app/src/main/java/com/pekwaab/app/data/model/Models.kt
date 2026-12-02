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

/**
 * One OBD-II sample sent to `POST /v1/obd2/telemetry`.
 *
 * The service only applies the state of charge; speed, RPM and voltage are optional context and
 * are omitted from the body when the adapter did not report them.
 */
@Serializable
data class Obd2TelemetryRequest(
    @SerialName("soc_percent") val socPercent: Double,
    @SerialName("speed_kmh") val speedKmh: Double? = null,
    val rpm: Double? = null,
    val voltage: Double? = null,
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
    /** Battery state of charge after the trip, computed by the domain for electric/hybrid cars. */
    @SerialName("soc_after_percent") val socAfterPercent: Double? = null,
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

/** One waypoint sent to `POST /v1/route`. */
@Serializable
data class RouteWaypoint(
    val lat: Double,
    val lon: Double,
    @SerialName("timestamp_ms") val timestampMs: Long = 0L,
)

/** `POST /v1/route` body. */
@Serializable
data class RouteRequest(
    val waypoints: List<RouteWaypoint>,
)

/**
 * `POST /v1/route` response.
 *
 * [geometry] is the polyline the app draws and thins before asking for the energy estimate; it may
 * contain many points even for two waypoints.
 */
@Serializable
data class Route(
    val geometry: List<TripPoint> = emptyList(),
    @SerialName("distance_m") val distanceM: Double = 0.0,
    @SerialName("duration_s") val durationS: Double = 0.0,
)

/** `kind` of a place from `GET /v1/search`, see docs/API.md. */
@Serializable
enum class PlaceKind {
    @SerialName("fuel")
    FUEL,

    @SerialName("charging")
    CHARGING,

    @SerialName("food")
    FOOD,

    @SerialName("parking")
    PARKING,

    @SerialName("lodging")
    LODGING,

    @SerialName("shop")
    SHOP,

    @SerialName("attraction")
    ATTRACTION,

    @SerialName("other")
    OTHER,
}

fun PlaceKind.displayName(): String = when (this) {
    PlaceKind.FUEL -> "Fuel"
    PlaceKind.CHARGING -> "Charging"
    PlaceKind.FOOD -> "Food"
    PlaceKind.PARKING -> "Parking"
    PlaceKind.LODGING -> "Lodging"
    PlaceKind.SHOP -> "Shop"
    PlaceKind.ATTRACTION -> "Attraction"
    PlaceKind.OTHER -> "Place"
}

/** One result of `GET /v1/search?q=&bbox=&limit=`. */
@Serializable
data class Place(
    val id: String = "",
    val name: String = "",
    val kind: PlaceKind = PlaceKind.OTHER,
    val lat: Double = 0.0,
    val lon: Double = 0.0,
    val address: String? = null,
)

/** `kind` of a traffic incident from `GET /v1/traffic`, see docs/API.md. */
@Serializable
enum class TrafficKind {
    @SerialName("jam")
    JAM,

    @SerialName("accident")
    ACCIDENT,

    @SerialName("construction")
    CONSTRUCTION,

    @SerialName("road_closure")
    ROAD_CLOSURE,

    @SerialName("hazard")
    HAZARD,

    @SerialName("weather")
    WEATHER,
}

fun TrafficKind.displayName(): String = when (this) {
    TrafficKind.JAM -> "Traffic jam"
    TrafficKind.ACCIDENT -> "Accident"
    TrafficKind.CONSTRUCTION -> "Construction"
    TrafficKind.ROAD_CLOSURE -> "Road closure"
    TrafficKind.HAZARD -> "Hazard"
    TrafficKind.WEATHER -> "Weather"
}

/** One incident from `GET /v1/traffic?bbox=`. */
@Serializable
data class TrafficIncident(
    val id: String = "",
    val kind: TrafficKind = TrafficKind.HAZARD,
    val lat: Double = 0.0,
    val lon: Double = 0.0,
    /** 1 (light) to 3 (blocked). */
    val severity: Int = 1,
    @SerialName("delay_s") val delayS: Long? = null,
    @SerialName("reported_at_ms") val reportedAtMs: Long = 0L,
    @SerialName("expires_at_ms") val expiresAtMs: Long = 0L,
    /** Data provider, kept for attribution and licence separation. */
    val source: String = "",
)

/** Connector standards reported by `GET /v1/charging/stations` and inside a charging plan. */
@Serializable
enum class ConnectorType {
    @SerialName("type2")
    TYPE2,

    @SerialName("ccs2")
    CCS2,

    @SerialName("chademo")
    CHADEMO,

    @SerialName("nacs")
    NACS,

    @SerialName("schuko")
    SCHUKO,
}

/** A charging station inside a `POST /v1/charging/plan` answer. */
@Serializable
data class ChargingStation(
    val id: String = "",
    val name: String = "",
    val lat: Double = 0.0,
    val lon: Double = 0.0,
    @SerialName("power_kw") val powerKw: Double = 0.0,
    val connectors: List<ConnectorType> = emptyList(),
    @SerialName("price_per_kwh") val pricePerKwh: Double? = null,
    val available: Int? = null,
    val total: Int? = null,
)

/** One recommended charging stop. */
@Serializable
data class ChargingStop(
    val station: ChargingStation = ChargingStation(),
    /** Distance from the route start, in metres. */
    @SerialName("at_distance_m") val atDistanceM: Double = 0.0,
    @SerialName("arrival_soc_percent") val arrivalSocPercent: Double = 0.0,
    @SerialName("departure_soc_percent") val departureSocPercent: Double = 0.0,
    @SerialName("charge_minutes") val chargeMinutes: Double = 0.0,
)

/** `POST /v1/charging/plan` response. */
@Serializable
data class ChargingPlan(
    val stops: List<ChargingStop> = emptyList(),
    @SerialName("total_charge_minutes") val totalChargeMinutes: Double = 0.0,
    @SerialName("total_distance_m") val totalDistanceM: Double = 0.0,
    val feasible: Boolean = false,
)

/**
 * `POST /v1/charging/plan` body.
 *
 * The service defaults to an 80% start and a 10% reserve; both are always sent because its request
 * struct expects numbers, never `null`.
 */
@Serializable
data class ChargingPlanRequest(
    val points: List<TripPoint>,
    @SerialName("start_soc_percent") val startSocPercent: Double = 80.0,
    @SerialName("reserve_percent") val reservePercent: Double = 10.0,
)
