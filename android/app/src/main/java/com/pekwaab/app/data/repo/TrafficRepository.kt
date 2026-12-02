package com.pekwaab.app.data.repo

import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.local.CacheDao
import com.pekwaab.app.data.local.CachedTrafficEntity
import com.pekwaab.app.data.model.TrafficIncident
import com.pekwaab.app.data.model.TrafficKind
import com.pekwaab.app.util.BoundingBox
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/** Traffic as last seen, with the timestamp and whether the data came from the local cache. */
data class TrafficSnapshot(
    val incidents: List<TrafficIncident> = emptyList(),
    val cachedAtMs: Long? = null,
    val fromCache: Boolean = false,
)

/**
 * Traffic incidents (`GET /v1/traffic?bbox=`) with an offline cache.
 *
 * Every successful refresh replaces the cached list; a failed refresh serves the cache and marks the
 * snapshot as cached.
 */
class TrafficRepository(
    private val api: PekwaabApi,
    private val dao: CacheDao,
) {
    private val _snapshot = MutableStateFlow(TrafficSnapshot())
    val snapshot: StateFlow<TrafficSnapshot> = _snapshot.asStateFlow()

    /** Fills the in-memory snapshot from Room without touching the network. */
    suspend fun loadCached(): TrafficSnapshot {
        val cachedAt = dao.trafficCachedAt()
        val snapshot = TrafficSnapshot(
            incidents = dao.traffic().map { it.toModel() },
            cachedAtMs = cachedAt,
            fromCache = cachedAt != null,
        )
        if (_snapshot.value.incidents.isEmpty()) {
            _snapshot.value = snapshot
        }
        return snapshot
    }

    /** Refreshes incidents around a point (used before a route or when the screen opens). */
    suspend fun refresh(lat: Double, lon: Double, radiusMeters: Double = DEFAULT_RADIUS_M): TrafficSnapshot =
        refreshForBox(BoundingBox.around(lat, lon, radiusMeters))

    /** Refreshes incidents for an arbitrary area, e.g. the planned route box plus its corridor. */
    suspend fun refreshForBox(box: BoundingBox): TrafficSnapshot = try {
        val incidents = api.getTraffic(box).sortedWith(
            compareByDescending<TrafficIncident> { it.severity }.thenByDescending { it.reportedAtMs },
        )
        val now = System.currentTimeMillis()
        dao.replaceTraffic(incidents.map { it.toEntity(now) }, now)
        TrafficSnapshot(incidents = incidents, cachedAtMs = now, fromCache = false)
            .also { _snapshot.value = it }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        val cachedAt = dao.trafficCachedAt()
        val cached = dao.traffic().map { it.toModel() }
        if (cachedAt == null) throw e
        TrafficSnapshot(incidents = cached, cachedAtMs = cachedAt, fromCache = true)
            .also { _snapshot.value = it }
    }

    private fun TrafficIncident.toEntity(cachedAtMs: Long): CachedTrafficEntity = CachedTrafficEntity(
        id = id,
        kind = kind.name,
        lat = lat,
        lon = lon,
        severity = severity,
        delayS = delayS,
        reportedAtMs = reportedAtMs,
        expiresAtMs = expiresAtMs,
        source = source,
        cachedAtMs = cachedAtMs,
    )

    private fun CachedTrafficEntity.toModel(): TrafficIncident = TrafficIncident(
        id = id,
        kind = runCatching { TrafficKind.valueOf(kind) }.getOrDefault(TrafficKind.HAZARD),
        lat = lat,
        lon = lon,
        severity = severity,
        delayS = delayS,
        reportedAtMs = reportedAtMs,
        expiresAtMs = expiresAtMs,
        source = source,
    )

    companion object {
        /** Traffic is useful over a wider area than hazards: a 5 km box around the current fix. */
        const val DEFAULT_RADIUS_M = 5_000.0
    }
}
