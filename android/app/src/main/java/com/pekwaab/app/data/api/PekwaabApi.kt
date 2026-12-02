package com.pekwaab.app.data.api

import com.pekwaab.app.BuildConfig
import com.pekwaab.app.data.model.ChargingPlan
import com.pekwaab.app.data.model.ChargingPlanRequest
import com.pekwaab.app.data.model.Hazard
import com.pekwaab.app.data.model.HazardAlert
import com.pekwaab.app.data.model.HazardKind
import com.pekwaab.app.data.model.HazardReportRequest
import com.pekwaab.app.data.model.HazardVoteRequest
import com.pekwaab.app.data.model.Health
import com.pekwaab.app.data.model.Obd2TelemetryRequest
import com.pekwaab.app.data.model.Place
import com.pekwaab.app.data.model.Route
import com.pekwaab.app.data.model.RouteRequest
import com.pekwaab.app.data.model.RouteWaypoint
import com.pekwaab.app.data.model.TrafficIncident
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.data.model.TripEstimateRequest
import com.pekwaab.app.data.model.TripPoint
import com.pekwaab.app.data.model.VehicleProfile
import com.pekwaab.app.util.BoundingBox
import com.pekwaab.app.util.Geo
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.logging.HttpLoggingInterceptor
import java.io.IOException
import java.util.concurrent.TimeUnit

/** HTTP error reported by the backend, or a transport failure. */
class ApiException(
    val status: Int,
    message: String,
) : IOException(message)

/**
 * Thin client for the Pekwaab API (`docs/API.md`).
 *
 * This is the only class that knows about HTTP and JSON. Repositories wrap it and the UI only
 * talks to repositories.
 */
class PekwaabApi(
    baseUrl: String = BuildConfig.API_BASE_URL,
    private val client: OkHttpClient = defaultClient(),
    private val json: Json = PekwaabJson,
) : Obd2TelemetryApi {
    private val root: String = baseUrl.trimEnd('/')

    /**
     * OBD-II bodies omit unavailable gauges instead of sending explicit `null`s. The state of
     * charge is required, so it is always present.
     */
    private val telemetryJson: Json = Json(from = json) {
        explicitNulls = false
        encodeDefaults = false
    }

    suspend fun health(): Health =
        json.decodeFromString(Health.serializer(), request("GET", "/health"))

    /** Returns `null` when the backend answers 404, i.e. no profile saved yet. */
    suspend fun getVehicle(): VehicleProfile? = try {
        json.decodeFromString(VehicleProfile.serializer(), request("GET", "/v1/vehicle"))
    } catch (e: ApiException) {
        if (e.status == 404) null else throw e
    }

    suspend fun putVehicle(profile: VehicleProfile): VehicleProfile {
        val body = json.encodeToString(VehicleProfile.serializer(), profile)
        val response = request("PUT", "/v1/vehicle", body)
        return if (response.isBlank()) {
            profile
        } else {
            json.decodeFromString(VehicleProfile.serializer(), response)
        }
    }

    /**
     * Applies one OBD-II sample to the stored profile (`POST /v1/obd2/telemetry`).
     *
     * The backend answers 404 when no profile exists; [ApiException.status] carries that code so
     * the caller can treat it as "not configured" instead of a transient failure.
     */
    override suspend fun postObd2Telemetry(telemetry: Obd2TelemetryRequest): VehicleProfile? {
        val body = telemetryJson.encodeToString(Obd2TelemetryRequest.serializer(), telemetry)
        val response = request("POST", "/v1/obd2/telemetry", body)
        return if (response.isBlank()) {
            null
        } else {
            json.decodeFromString(VehicleProfile.serializer(), response)
        }
    }

    suspend fun estimateTrip(points: TripEstimateRequest): TripEstimate {
        val body = json.encodeToString(TripEstimateRequest.serializer(), points)
        val response = request("POST", "/v1/trips/estimate", body)
        return json.decodeFromString(TripEstimate.serializer(), response)
    }

    /** Plans a route through [waypoints] (`POST /v1/route`). */
    suspend fun planRoute(waypoints: List<RouteWaypoint>): Route {
        val body = json.encodeToString(RouteRequest.serializer(), RouteRequest(waypoints))
        val response = request("POST", "/v1/route", body)
        return json.decodeFromString(Route.serializer(), response)
    }

    /**
     * Place search (`GET /v1/search`).
     *
     * The backend requires 2–120 characters and 1–20 results; the repository trims the query before
     * calling this method.
     */
    suspend fun searchPlaces(query: String, box: BoundingBox? = null, limit: Int = 10): List<Place> {
        val response = request("GET", "/v1/search") {
            addQueryParameter("q", query)
            if (box != null) addQueryParameter("bbox", box.toQuery())
            addQueryParameter("limit", limit.toString())
        }
        return json.decodeFromString(ListSerializer(Place.serializer()), response)
    }

    suspend fun getTraffic(box: BoundingBox): List<TrafficIncident> {
        val response = request("GET", "/v1/traffic") { addQueryParameter("bbox", box.toQuery()) }
        return json.decodeFromString(ListSerializer(TrafficIncident.serializer()), response)
    }

    /** Plans charging stops for a route (`POST /v1/charging/plan`). */
    suspend fun planCharging(points: List<TripPoint>, startSocPercent: Double = 80.0): ChargingPlan {
        val body = json.encodeToString(
            ChargingPlanRequest.serializer(),
            ChargingPlanRequest(points = points, startSocPercent = startSocPercent),
        )
        val response = request("POST", "/v1/charging/plan", body)
        return json.decodeFromString(ChargingPlan.serializer(), response)
    }

    suspend fun getHazards(box: BoundingBox): List<Hazard> {
        val response = request("GET", "/v1/hazards") { addQueryParameter("bbox", box.toQuery()) }
        return json.decodeFromString(ListSerializer(Hazard.serializer()), response)
    }

    /**
     * Hazards ahead of the driver (`GET /v1/alerts`).
     *
     * The domain filters by the look-ahead cone and distance and returns the nearest five; the app
     * forwards its position and motion and never filters or sorts the answer itself. Missing
     * [headingDeg] or [speedMps] are omitted so the backend applies its own defaults.
     */
    suspend fun getHazardAlerts(
        lat: Double,
        lon: Double,
        headingDeg: Double? = null,
        speedMps: Double? = null,
        lookaheadM: Double? = null,
    ): List<HazardAlert> {
        val response = request("GET", "/v1/alerts") {
            addQueryParameter("lat", Geo.apiNumber(lat))
            addQueryParameter("lon", Geo.apiNumber(lon))
            if (headingDeg != null) addQueryParameter("heading", Geo.apiNumber(headingDeg))
            if (speedMps != null) addQueryParameter("speed_mps", Geo.apiNumber(speedMps))
            if (lookaheadM != null) addQueryParameter("lookahead_m", Geo.apiNumber(lookaheadM))
        }
        return json.decodeFromString(ListSerializer(HazardAlert.serializer()), response)
    }

    /**
     * Reports a hazard.
     *
     * [idempotencyKey] is forwarded as `Idempotency-Key` so retries of a queued offline report
     * cannot create duplicates on the backend.
     */
    suspend fun reportHazard(
        kind: HazardKind,
        lat: Double,
        lon: Double,
        reportedAtMs: Long,
        idempotencyKey: String? = null,
    ): Hazard? {
        val body = json.encodeToString(
            HazardReportRequest.serializer(),
            HazardReportRequest(kind = kind, lat = lat, lon = lon, reportedAtMs = reportedAtMs),
        )
        val headers = if (idempotencyKey != null) mapOf("Idempotency-Key" to idempotencyKey) else emptyMap()
        val response = request("POST", "/v1/hazards", body, headers = headers)
        return if (response.isBlank()) {
            null
        } else {
            json.decodeFromString(Hazard.serializer(), response)
        }
    }

    suspend fun voteHazard(id: String, confirm: Boolean) {
        val body = json.encodeToString(
            HazardVoteRequest.serializer(),
            HazardVoteRequest(vote = if (confirm) "confirm" else "deny"),
        )
        request("POST", "/v1/hazards/$id/votes", body)
    }

    private suspend fun request(
        method: String,
        path: String,
        body: String? = null,
        headers: Map<String, String> = emptyMap(),
        query: HttpUrl.Builder.() -> Unit = {},
    ): String = withContext(Dispatchers.IO) {
        val url = (root + path).toHttpUrl().newBuilder().apply(query).build()
        val builder = Request.Builder().url(url).header("Accept", "application/json")
        headers.forEach { (name, value) -> builder.header(name, value) }
        when (method) {
            "GET" -> builder.get()
            "POST" -> builder.post((body ?: "{}").toRequestBody(JSON_MEDIA_TYPE))
            "PUT" -> builder.put((body ?: "{}").toRequestBody(JSON_MEDIA_TYPE))
            else -> throw IllegalArgumentException("Unsupported method $method")
        }
        client.newCall(builder.build()).execute().use { response ->
            val payload = response.body?.string().orEmpty()
            if (!response.isSuccessful) {
                throw ApiException(response.code, errorMessage(payload, response.code))
            }
            payload
        }
    }

    private fun errorMessage(payload: String, status: Int): String {
        val fromBody = runCatching {
            json.parseToJsonElement(payload).jsonObject["error"]?.jsonPrimitive?.content
        }.getOrNull()
        return fromBody ?: "HTTP $status"
    }

    companion object {
        private val JSON_MEDIA_TYPE = "application/json; charset=utf-8".toMediaType()

        /** JSON configuration shared by requests and responses. */
        @JvmField
        val PekwaabJson: Json = Json {
            ignoreUnknownKeys = true
            coerceInputValues = true
            encodeDefaults = true
            explicitNulls = true
        }

        fun defaultClient(): OkHttpClient {
            val logging = HttpLoggingInterceptor().apply {
                level = if (BuildConfig.DEBUG) {
                    HttpLoggingInterceptor.Level.BASIC
                } else {
                    HttpLoggingInterceptor.Level.NONE
                }
            }
            return OkHttpClient.Builder()
                .connectTimeout(10, TimeUnit.SECONDS)
                .readTimeout(20, TimeUnit.SECONDS)
                .writeTimeout(20, TimeUnit.SECONDS)
                .addInterceptor(logging)
                .build()
        }
    }
}
