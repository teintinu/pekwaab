package com.pekwaab.app.data.model

import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class HazardAlertParsingTest {

    /** Same configuration as `PekwaabApi.PekwaabJson`. */
    private val json = Json {
        ignoreUnknownKeys = true
        coerceInputValues = true
        encodeDefaults = true
        explicitNulls = true
    }

    private fun decode(payload: String): List<HazardAlert> =
        json.decodeFromString(ListSerializer(HazardAlert.serializer()), payload)

    @Test
    fun `full alerts response decodes every field`() {
        val payload = """
            [{"hazard_id":"h1","kind":"pothole","distance_m":222.0,"bearing_deg":90.0,"eta_s":22.0},
             {"hazard_id":"h2","kind":"flooding","distance_m":610.5,"bearing_deg":91.4,"eta_s":61.0}]
        """.trimIndent()

        val alerts = decode(payload)

        assertEquals(2, alerts.size)
        assertEquals("h1", alerts[0].hazardId)
        assertEquals(HazardKind.POTHOLE, alerts[0].kind)
        assertEquals(222.0, alerts[0].distanceM, 0.0)
        assertEquals(90.0, alerts[0].bearingDeg, 0.0)
        assertEquals(22.0, alerts[0].etaS!!, 0.0)
        assertEquals(HazardKind.FLOODING, alerts[1].kind)
    }

    @Test
    fun `empty alerts response decodes to an empty list`() {
        assertTrue(decode("[]").isEmpty())
    }

    @Test
    fun `missing eta decodes to null`() {
        val payload = """[{"hazard_id":"h1","kind":"pothole","distance_m":120.0,"bearing_deg":45.0}]"""

        val alert = decode(payload).single()

        assertNull(alert.etaS)
        assertEquals(120.0, alert.distanceM, 0.0)
    }

    @Test
    fun `unknown kind falls back to the generic hazard`() {
        val payload = """[{"hazard_id":"h9","kind":"meteor","distance_m":80.0,"bearing_deg":10.0}]"""

        val alert = decode(payload).single()

        assertEquals(HazardKind.HAZARD, alert.kind)
    }
}
