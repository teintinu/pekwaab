package com.pekwaab.app.data.repo

import com.pekwaab.app.R
import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.local.CacheDao
import com.pekwaab.app.data.local.CachedRoutePlanEntity
import com.pekwaab.app.data.model.ChargingPlan
import com.pekwaab.app.data.model.RoutePlan
import com.pekwaab.app.data.model.RouteWaypoint
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.data.model.TripEstimateRequest
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.util.RouteGeometry
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.serialization.json.Json

/**
 * The route plan as last seen by the planner, plus where it came from.
 *
 * [error] is only set when the API failed and there was no cached plan to fall back to; a served
 * cache is marked by [fromCache] and [cachedAtMs] instead, so the UI can show the Cached badge.
 */
data class RoutePlanSnapshot(
    val plan: RoutePlan? = null,
    val fromCache: Boolean = false,
    val cachedAtMs: Long? = null,
    val planning: Boolean = false,
    val error: UiText? = null,
    /** The route worked but the energy estimate did not; the rest of the plan is still usable. */
    val estimateError: UiText? = null,
    /** The route worked but charging could not be planned (combustion car, no profile, ...). */
    val chargingError: UiText? = null,
)

/**
 * Route planning (`POST /v1/route`, `/v1/trips/estimate`, `/v1/charging/plan`) with an offline cache.
 *
 * A successful route is thinned to at most [RouteGeometry.MAX_ESTIMATE_POINTS] points and sent to
 * the estimate and charging services with the same points. The whole plan is persisted as one JSON
 * document, so a failed request (or a cold start without connectivity) serves the last plan and the
 * screen labels it as cached.
 */
class RouteRepository(
    private val api: PekwaabApi,
    private val dao: CacheDao,
    private val json: Json,
) {
    private val _snapshot = MutableStateFlow(RoutePlanSnapshot())
    val snapshot: StateFlow<RoutePlanSnapshot> = _snapshot.asStateFlow()

    /** Fills the in-memory snapshot from Room without touching the network. */
    suspend fun loadCached(): RoutePlanSnapshot {
        val cached = dao.routePlan() ?: return _snapshot.value
        val plan = decode(cached.payload) ?: return _snapshot.value
        val snapshot = RoutePlanSnapshot(
            plan = plan,
            fromCache = true,
            cachedAtMs = cached.cachedAtMs,
        )
        _snapshot.value = snapshot
        return snapshot
    }

    /**
     * Plans a route from [originLat]/[originLon] to [destinationLat]/[destinationLon], then asks for
     * the energy estimate and the charging plan. [startSocPercent] is the vehicle's current battery
     * level, when known; the charging service defaults to 80%.
     */
    suspend fun plan(
        originLat: Double,
        originLon: Double,
        destinationLat: Double,
        destinationLon: Double,
        destinationLabel: String,
        startSocPercent: Double? = null,
    ): RoutePlanSnapshot {
        _snapshot.value = _snapshot.value.copy(planning = true, error = null, estimateError = null, chargingError = null)
        if (!validCoordinate(originLat, originLon) || !validCoordinate(destinationLat, destinationLon)) {
            return failed(UiText.Res(R.string.route_error_invalid_coordinates))
        }
        val route = try {
            api.planRoute(
                listOf(
                    RouteWaypoint(lat = originLat, lon = originLon),
                    RouteWaypoint(lat = destinationLat, lon = destinationLon),
                ),
            )
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            return fallBackToCache(e.message)
        }
        if (route.geometry.size < 2 || route.distanceM <= 0.0 || route.durationS <= 0.0) {
            return failed(UiText.Res(R.string.route_error_empty_route))
        }

        val points = RouteGeometry.thin(route.geometry)
        var estimate: TripEstimate? = null
        var estimateError: UiText? = null
        if (points.size >= 2) {
            try {
                estimate = api.estimateTrip(TripEstimateRequest(points))
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                estimateError = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.route_error_estimate)
            }
        } else {
            estimateError = UiText.Res(R.string.route_error_too_short)
        }

        var charging: ChargingPlan? = null
        var chargingError: UiText? = null
        if (points.size >= 2) {
            try {
                charging = api.planCharging(points, startSocPercent ?: DEFAULT_START_SOC)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                chargingError = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.route_error_charging)
            }
        }

        val now = System.currentTimeMillis()
        val plan = RoutePlan(
            route = route,
            estimate = estimate,
            charging = charging,
            destinationLabel = destinationLabel,
            originLat = originLat,
            originLon = originLon,
            destinationLat = destinationLat,
            destinationLon = destinationLon,
            savedAtMs = now,
        )
        dao.putRoutePlan(
            CachedRoutePlanEntity(
                payload = json.encodeToString(RoutePlan.serializer(), plan),
                cachedAtMs = now,
            ),
        )
        return RoutePlanSnapshot(
            plan = plan,
            fromCache = false,
            cachedAtMs = now,
            planning = false,
            estimateError = estimateError,
            chargingError = chargingError,
        ).also { _snapshot.value = it }
    }

    /** Removes the persisted route plan and clears the in-memory state. */
    suspend fun clear() {
        dao.clearRoutePlan()
        _snapshot.value = RoutePlanSnapshot()
    }

    private suspend fun fallBackToCache(reason: String?): RoutePlanSnapshot {
        val cached = dao.routePlan()
        val plan = cached?.let { decode(it.payload) }
        if (cached == null || plan == null) {
            return failed(
                if (reason.isNullOrBlank()) {
                    UiText.Res(R.string.route_error_plan)
                } else {
                    UiText.Res(R.string.route_error_plan_detail, listOf(reason))
                },
            )
        }
        return RoutePlanSnapshot(
            plan = plan,
            fromCache = true,
            cachedAtMs = cached.cachedAtMs,
            planning = false,
        ).also { _snapshot.value = it }
    }

    private fun failed(message: UiText): RoutePlanSnapshot =
        _snapshot.value.copy(planning = false, error = message).also { _snapshot.value = it }

    private fun decode(payload: String): RoutePlan? =
        runCatching { json.decodeFromString(RoutePlan.serializer(), payload) }.getOrNull()

    private fun validCoordinate(lat: Double, lon: Double): Boolean =
        lat.isFinite() && lon.isFinite() && lat in -90.0..90.0 && lon in -180.0..180.0

    companion object {
        /** Fallback origin when there is no GPS fix: central São Paulo (Praça da Sé). */
        const val DEFAULT_LAT = -23.5505
        const val DEFAULT_LON = -46.6333

        /** Charging service default when the vehicle profile carries no state of charge. */
        const val DEFAULT_START_SOC = 80.0

        /** Offline coverage corridor mandated by the domain (`PlanOfflineCoverage`). */
        const val ROUTE_CORRIDOR_M = 3_000.0
    }
}
