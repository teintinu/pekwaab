package com.pekwaab.app.data.repo

import android.annotation.SuppressLint
import android.content.Context
import android.location.Location
import android.os.Looper
import com.google.android.gms.location.FusedLocationProviderClient
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import com.pekwaab.app.R
import com.pekwaab.app.data.api.ApiException
import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.local.CacheDao
import com.pekwaab.app.data.local.CachedEstimateEntity
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.data.model.TripEstimateRequest
import com.pekwaab.app.data.model.TripPoint
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.util.BoundingBox
import com.pekwaab.app.util.Geo
import com.pekwaab.app.util.hasLocationPermission
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.json.Json
import kotlin.coroutines.resume

/** Snapshot of the tracking session consumed by the UI and the car screen. */
data class TrackingState(
    val tracking: Boolean = false,
    val speedKmh: Double = 0.0,
    val altitudeM: Double? = null,
    val distanceM: Double = 0.0,
    val pointCount: Int = 0,
    val latitude: Double? = null,
    val longitude: Double? = null,
    /** Direction of travel derived from the last two fixes, degrees clockwise from north. */
    val headingDeg: Double? = null,
    /** Capture time of the last accepted fix; a new session ignores the previous session's one. */
    val lastFixAtMs: Long? = null,
    val estimate: TripEstimate? = null,
    val estimateFromCache: Boolean = false,
    val estimateCachedAtMs: Long? = null,
    val error: UiText? = null,
) {
    /** Speed in metres per second, the unit `GET /v1/alerts` expects. */
    val speedMps: Double
        get() = speedKmh / 3.6
}

/**
 * Location tracking and energy estimation.
 *
 * Keeps the last [MAX_POINTS] GPS samples in memory and sends the most recent [ESTIMATE_POINTS] to
 * `POST /v1/trips/estimate`. Energy is never computed locally: when the API is unreachable the last
 * cached estimate is shown, flagged with [TrackingState.estimateFromCache].
 */
class TrackingRepository(
    private val context: Context,
    private val api: PekwaabApi,
    private val dao: CacheDao,
    private val json: Json,
) {
    private val fused: FusedLocationProviderClient =
        LocationServices.getFusedLocationProviderClient(context)

    private val _state = MutableStateFlow(TrackingState())
    val state: StateFlow<TrackingState> = _state.asStateFlow()

    private val points = ArrayDeque<TripPoint>()
    private var callback: LocationCallback? = null

    /** Starts location updates. Returns `false` when the permission is missing. */
    @SuppressLint("MissingPermission")
    fun start(): Boolean {
        if (callback != null) return true
        if (!context.hasLocationPermission()) {
            _state.update { it.copy(error = UiText.Res(R.string.drive_permission_required)) }
            return false
        }
        val request = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, UPDATE_INTERVAL_MS)
            .setMinUpdateIntervalMillis(MIN_UPDATE_INTERVAL_MS)
            .setMaxUpdateDelayMillis(MAX_UPDATE_DELAY_MS)
            .build()
        val locationCallback = object : LocationCallback() {
            override fun onLocationResult(result: LocationResult) {
                result.lastLocation?.let(::onLocation)
            }
        }
        return try {
            fused.requestLocationUpdates(request, locationCallback, Looper.getMainLooper())
            callback = locationCallback
            _state.update { it.copy(tracking = true, error = null) }
            true
        } catch (e: SecurityException) {
            _state.update {
                it.copy(
                    tracking = false,
                    error = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.hazards_error_location),
                )
            }
            false
        }
    }

    fun stop() {
        callback?.let { fused.removeLocationUpdates(it) }
        callback = null
        _state.update { it.copy(tracking = false, headingDeg = null) }
    }

    /** Recomputes the energy estimate from the last points. Returns `null` with fewer than 2 points. */
    suspend fun refreshEstimate(): TripEstimate? {
        val snapshot = points.toList()
        if (snapshot.size < 2) return null
        return try {
            val estimate = api.estimateTrip(TripEstimateRequest(snapshot.takeLast(ESTIMATE_POINTS)))
            val now = System.currentTimeMillis()
            dao.putEstimate(
                CachedEstimateEntity(
                    payload = json.encodeToString(TripEstimate.serializer(), estimate),
                    cachedAtMs = now,
                ),
            )
            _state.update {
                it.copy(
                    estimate = estimate,
                    estimateFromCache = false,
                    estimateCachedAtMs = now,
                    error = null,
                )
            }
            estimate
        } catch (e: CancellationException) {
            throw e
        } catch (e: ApiException) {
            fallBackToCachedEstimate(e.message)
        } catch (e: Exception) {
            fallBackToCachedEstimate(e.message)
        }
    }

    private suspend fun fallBackToCachedEstimate(reason: String?): TripEstimate? {
        val cached = dao.estimate()
        if (cached == null) {
            _state.update {
                it.copy(error = reason?.let(UiText::Raw) ?: UiText.Res(R.string.route_error_estimate))
            }
            return null
        }
        val estimate = runCatching {
            json.decodeFromString(TripEstimate.serializer(), cached.payload)
        }.getOrNull()
        if (estimate == null) {
            _state.update {
                it.copy(error = reason?.let(UiText::Raw) ?: UiText.Res(R.string.route_error_estimate))
            }
            return null
        }
        _state.update {
            it.copy(
                estimate = estimate,
                estimateFromCache = true,
                estimateCachedAtMs = cached.cachedAtMs,
                error = null,
            )
        }
        return estimate
    }

    /** Last successful estimate from the cache, for an offline cold start. */
    suspend fun cachedEstimate(): TripEstimate? {
        val cached = dao.estimate() ?: return null
        val estimate = runCatching {
            json.decodeFromString(TripEstimate.serializer(), cached.payload)
        }.getOrNull() ?: return null
        _state.update {
            it.copy(
                estimate = estimate,
                estimateFromCache = true,
                estimateCachedAtMs = cached.cachedAtMs,
            )
        }
        return estimate
    }

    /** Bounding box of the current trip, or `null` before two points were recorded. */
    fun tripBoundingBox(): BoundingBox? {
        if (points.size < 2) return null
        var minLat = Double.MAX_VALUE
        var minLon = Double.MAX_VALUE
        var maxLat = -Double.MAX_VALUE
        var maxLon = -Double.MAX_VALUE
        points.forEach { point ->
            if (point.lat < minLat) minLat = point.lat
            if (point.lat > maxLat) maxLat = point.lat
            if (point.lon < minLon) minLon = point.lon
            if (point.lon > maxLon) maxLon = point.lon
        }
        // The domain caches a route bbox padded by a 3 km corridor; mirror that for the trip box.
        return BoundingBox(minLon, minLat, maxLon, maxLat).paddedByMeters(ROUTE_CORRIDOR_M)
    }

    /** Best known position: the last tracked point, or a single fresh fix. */
    @SuppressLint("MissingPermission")
    suspend fun currentLatLon(): Pair<Double, Double>? {
        _state.value.let { current ->
            val lat = current.latitude
            val lon = current.longitude
            if (lat != null && lon != null) return lat to lon
        }
        if (!context.hasLocationPermission()) return null
        return suspendCancellableCoroutine { continuation ->
            fused.getCurrentLocation(Priority.PRIORITY_BALANCED_POWER_ACCURACY, null)
                .addOnCompleteListener { task ->
                    if (continuation.isActive) {
                        continuation.resume(task.result?.let { it.latitude to it.longitude })
                    }
                }
        }
    }

    private fun onLocation(location: Location) {
        val point = TripPoint(
            lat = location.latitude,
            lon = location.longitude,
            altitudeM = if (location.hasAltitude()) location.altitude else null,
            timestampMs = location.time,
        )
        val previous = points.lastOrNull()
        val added = if (previous == null) {
            0.0
        } else {
            Geo.haversineMeters(previous.lat, previous.lon, point.lat, point.lon)
        }
        points.addLast(point)
        while (points.size > MAX_POINTS) {
            points.removeFirst()
        }
        // Prefer the speed the fix carries; a fix without one falls back to the last two fixes.
        val fixSpeedMps = previous?.let { before ->
            val elapsedS = (point.timestampMs - before.timestampMs) / 1_000.0
            if (elapsedS > 0.0) added / elapsedS else null
        }
        val speedMps = when {
            location.hasSpeed() -> location.speed.toDouble().coerceAtLeast(0.0)
            fixSpeedMps != null -> fixSpeedMps.coerceAtLeast(0.0)
            else -> 0.0
        }
        // A stationary fix keeps the previous heading instead of reporting noise as north.
        val headingDeg = if (previous != null && added >= MIN_HEADING_DISTANCE_M) {
            Geo.initialBearingDegrees(previous.lat, previous.lon, point.lat, point.lon)
        } else {
            _state.value.headingDeg
        }
        _state.update { current ->
            current.copy(
                tracking = true,
                speedKmh = speedMps * 3.6,
                altitudeM = point.altitudeM ?: current.altitudeM,
                distanceM = current.distanceM + added,
                pointCount = points.size,
                latitude = point.lat,
                longitude = point.lon,
                headingDeg = headingDeg,
                lastFixAtMs = point.timestampMs,
            )
        }
    }

    companion object {
        private const val UPDATE_INTERVAL_MS = 1_000L
        private const val MIN_UPDATE_INTERVAL_MS = 500L
        private const val MAX_UPDATE_DELAY_MS = 2_000L
        private const val MAX_POINTS = 300
        private const val ESTIMATE_POINTS = 60
        /** Below this distance between fixes the bearing is GPS noise, not a direction. */
        private const val MIN_HEADING_DISTANCE_M = 2.0
        /** Offline coverage corridor mandated by the domain (`PlanOfflineCoverage`). */
        private const val ROUTE_CORRIDOR_M = 3_000.0
    }
}
