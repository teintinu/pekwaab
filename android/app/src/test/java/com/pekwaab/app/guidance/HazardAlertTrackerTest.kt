package com.pekwaab.app.guidance

import com.pekwaab.app.data.model.HazardAlert
import com.pekwaab.app.data.model.HazardKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class HazardAlertTrackerTest {

    private val tracker = HazardAlertTracker()

    private fun alert(id: String, distanceM: Double = 100.0): HazardAlert = HazardAlert(
        hazardId = id,
        kind = HazardKind.POTHOLE,
        distanceM = distanceM,
        bearingDeg = 90.0,
        etaS = 10.0,
    )

    @Test
    fun `no alerts announce nothing`() {
        assertNull(tracker.next(emptyList(), muted = false))
        assertTrue(tracker.announcedIds.isEmpty())
    }

    @Test
    fun `announces the nearest alert`() {
        val nearest = alert("near", 120.0)
        val farther = alert("far", 640.0)

        assertSame(nearest, tracker.next(listOf(nearest, farther), muted = false))
        assertEquals(setOf("near"), tracker.announcedIds)
    }

    @Test
    fun `does not announce the same id twice`() {
        val hazard = alert("same")

        assertSame(hazard, tracker.next(listOf(hazard), muted = false))
        assertNull(tracker.next(listOf(hazard), muted = false))
    }

    @Test
    fun `announces the next new hazard when the nearest was already spoken`() {
        val nearest = alert("near", 120.0)
        val next = alert("next", 300.0)

        assertSame(nearest, tracker.next(listOf(nearest, next), muted = false))
        assertSame(next, tracker.next(listOf(nearest, next), muted = false))
        assertEquals(setOf("near", "next"), tracker.announcedIds)
    }

    @Test
    fun `muted alerts are neither announced nor consumed`() {
        val hazard = alert("muted")

        assertNull(tracker.next(listOf(hazard), muted = true))
        assertTrue(tracker.announcedIds.isEmpty())
        // Unmuting can still announce the hazard that is still ahead.
        assertSame(hazard, tracker.next(listOf(hazard), muted = false))
    }

    @Test
    fun `reset clears the ids so a new trip can announce them again`() {
        val hazard = alert("trip")

        assertSame(hazard, tracker.next(listOf(hazard), muted = false))
        tracker.reset()

        assertTrue(tracker.announcedIds.isEmpty())
        assertSame(hazard, tracker.next(listOf(hazard), muted = false))
    }
}
