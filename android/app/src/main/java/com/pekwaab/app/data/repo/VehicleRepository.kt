package com.pekwaab.app.data.repo

import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.local.CacheDao
import com.pekwaab.app.data.local.CachedVehicleEntity
import com.pekwaab.app.data.model.VehicleProfile
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.Json

/** Vehicle profile plus where it came from, so the UI can label cached data. */
data class VehicleSnapshot(
    val profile: VehicleProfile?,
    val fromCache: Boolean = false,
    val cachedAtMs: Long? = null,
)

/**
 * Vehicle profile access (`GET`/`PUT /v1/vehicle`) with an offline cache.
 *
 * A successful read/write refreshes the cache; a failed read falls back to the last cached profile.
 */
class VehicleRepository(
    private val api: PekwaabApi,
    private val dao: CacheDao,
    private val json: Json,
) {

    suspend fun load(): VehicleSnapshot = try {
        val profile = api.getVehicle()
        val now = System.currentTimeMillis()
        if (profile == null) {
            dao.clearVehicle()
            VehicleSnapshot(profile = null, fromCache = false, cachedAtMs = now)
        } else {
            dao.putVehicle(
                CachedVehicleEntity(
                    payload = json.encodeToString(VehicleProfile.serializer(), profile),
                    cachedAtMs = now,
                ),
            )
            VehicleSnapshot(profile = profile, fromCache = false, cachedAtMs = now)
        }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        val cached = dao.vehicle() ?: throw e
        VehicleSnapshot(
            profile = json.decodeFromString(VehicleProfile.serializer(), cached.payload),
            fromCache = true,
            cachedAtMs = cached.cachedAtMs,
        )
    }

    /** Cache only, for screens that open while offline. */
    suspend fun cached(): VehicleSnapshot {
        val cached = dao.vehicle() ?: return VehicleSnapshot(profile = null)
        return VehicleSnapshot(
            profile = json.decodeFromString(VehicleProfile.serializer(), cached.payload),
            fromCache = true,
            cachedAtMs = cached.cachedAtMs,
        )
    }

    suspend fun save(profile: VehicleProfile): VehicleProfile {
        val saved = api.putVehicle(profile)
        dao.putVehicle(
            CachedVehicleEntity(
                payload = json.encodeToString(VehicleProfile.serializer(), saved),
                cachedAtMs = System.currentTimeMillis(),
            ),
        )
        return saved
    }
}
