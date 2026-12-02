package com.pekwaab.app.data.obd2

import com.pekwaab.app.data.api.ApiException
import com.pekwaab.app.data.api.Obd2TelemetryApi
import com.pekwaab.app.data.model.Obd2TelemetryRequest
import com.pekwaab.app.data.model.VehicleProfile
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/**
 * Best-effort upload behaviour against a fake endpoint: throttling, the 404 latch, disconnects and
 * payload contents. `Dispatchers.Unconfined` makes the fire-and-forget upload run inline, so no test
 * waits for real time.
 */
class TelemetrySyncTest {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
    private val obd2State = MutableStateFlow(Obd2State())
    private val online = MutableStateFlow(true)
    private var nowMs = 1_000L
    private var profileSocPercent: Double? = 72.0
    private val api = FakeTelemetryApi()
    private val sync = TelemetrySync(
        api = api,
        obd2State = obd2State,
        online = online,
        socProvider = { profileSocPercent },
        scope = scope,
        dispatch = Dispatchers.Unconfined,
        clock = { nowMs },
        log = { _, _ -> },
    )

    @Before
    fun start() {
        sync.start()
    }

    @After
    fun stop() {
        scope.cancel()
    }

    @Test
    fun `a 404 stops uploads until a profile is saved`() {
        var configured = false
        api.response = {
            if (!configured) throw ApiException(404, "vehicle not configured")
            VehicleProfile(batterySocPercent = 55.0)
        }

        connect(50.0)
        assertEquals(1, api.calls)
        assertEquals(TelemetrySyncStatus.NotConfigured, sync.status.value)
        assertEquals(72.0, api.requests.single().socPercent, 0.0)

        // Further samples are not attempted, even after the interval and a profile SoC change.
        nowMs += 60_000L
        profileSocPercent = 55.0
        connect(60.0)
        connect(61.0)
        assertEquals(1, api.calls)

        // Saving a profile clears the latch and allows an immediate upload.
        configured = true
        sync.onProfileSaved(VehicleProfile(batterySocPercent = 55.0))
        connect(62.0)

        assertEquals(2, api.calls)
        assertEquals(55.0, api.requests.last().socPercent, 0.0)
        assertEquals(TelemetrySyncStatus.Synced(nowMs), sync.status.value)
    }

    @Test
    fun `a disconnecting adapter resets the throttle`() {
        api.response = { VehicleProfile(batterySocPercent = 72.0) }

        connect(50.0)
        assertEquals(1, api.calls)

        nowMs += 1_000L
        connect(51.0)
        assertEquals("inside the 30 s window with the same SoC", 1, api.calls)

        obd2State.value = obd2State.value.copy(
            link = LinkState.Disconnected,
            telemetry = Obd2Telemetry(),
            updatedAtMs = null,
        )
        nowMs += 1_000L
        connect(52.0)

        assertEquals("the reconnected adapter may upload immediately", 2, api.calls)
    }

    @Test
    fun `samples are skipped while offline and sent once online`() {
        online.value = false
        connect(50.0)
        assertEquals(0, api.calls)

        online.value = true
        connect(51.0)

        assertEquals(1, api.calls)
        assertTrue(sync.status.value is TelemetrySyncStatus.Synced)
    }

    @Test
    fun `the body carries the state of charge and the available gauges`() {
        profileSocPercent = 61.0
        connect(Obd2Telemetry(speedKmh = 72.5, rpm = 2_100.0, voltage = 13.8))

        val request = api.requests.single()
        assertEquals(61.0, request.socPercent, 0.0)
        assertEquals(72.5, request.speedKmh!!, 0.0)
        assertEquals(2_100.0, request.rpm!!, 0.0)
        assertEquals(13.8, request.voltage!!, 0.0)
    }

    @Test
    fun `a manufacturer state of charge wins over the profile value`() {
        profileSocPercent = 72.0
        connect(Obd2Telemetry(speedKmh = 50.0, socPercent = 55.5))

        assertEquals(55.5, api.requests.single().socPercent, 0.0)
    }

    @Test
    fun `nothing is uploaded without a state of charge`() {
        profileSocPercent = null
        connect(50.0)
        nowMs += 60_000L
        connect(51.0)

        assertEquals(0, api.calls)
        assertEquals(TelemetrySyncStatus.Idle, sync.status.value)
    }

    @Test
    fun `a transient failure is ignored and the next interval retries`() {
        api.response = { throw ApiException(500, "boom") }

        connect(50.0)
        assertEquals(1, api.calls)
        assertEquals(TelemetrySyncStatus.Idle, sync.status.value)

        nowMs += 30_000L
        connect(51.0)
        assertEquals(2, api.calls)
    }

    private fun connect(speedKmh: Double, socPercent: Double? = null) {
        connect(Obd2Telemetry(speedKmh = speedKmh, socPercent = socPercent))
    }

    private fun connect(telemetry: Obd2Telemetry) {
        obd2State.value = Obd2State(
            link = LinkState.Connected(adapterName = "ELM327", address = "AA:BB:CC"),
            telemetry = telemetry,
            updatedAtMs = nowMs,
        )
    }

    private class FakeTelemetryApi : Obd2TelemetryApi {
        var calls = 0
        val requests = mutableListOf<Obd2TelemetryRequest>()

        /** Answer per call index; raise [ApiException] to simulate a backend error. */
        var response: (Int) -> VehicleProfile? = { null }

        override suspend fun postObd2Telemetry(telemetry: Obd2TelemetryRequest): VehicleProfile? {
            val index = calls
            calls++
            requests += telemetry
            return response(index)
        }
    }
}
