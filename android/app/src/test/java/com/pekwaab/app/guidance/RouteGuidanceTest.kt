package com.pekwaab.app.guidance

import com.pekwaab.app.data.model.ManeuverKind
import com.pekwaab.app.data.model.RouteStep
import com.pekwaab.app.data.model.TripPoint
import com.pekwaab.app.data.model.TurnModifier
import com.pekwaab.app.util.Geo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Guidance maths and announcement rules.
 *
 * The route is a straight west-east line on the equator, so one degree of longitude is exactly
 * [Geo.METERS_PER_DEGREE_LAT] metres with the helper's local projection and every expected distance
 * is an exact number.
 */
class RouteGuidanceTest {

    private fun point(lat: Double, lon: Double) = TripPoint(lat = lat, lon = lon, timestampMs = 0L)

    /** Longitude that sits [meters] along the straight route. */
    private fun lonFor(meters: Double): Double = meters / Geo.METERS_PER_DEGREE_LAT

    // 1001.88 m of route: depart 800 m, turn 100 m, arrive 101.88 m.
    private val geometry = listOf(point(0.0, 0.0), point(0.0, 0.009))
    private val depart = RouteStep(maneuver = ManeuverKind.DEPART, distanceM = 800.0)
    private val turn = RouteStep(
        maneuver = ManeuverKind.TURN,
        modifier = TurnModifier.RIGHT,
        roadName = "Rua A",
        distanceM = 100.0,
    )
    private val arrive = RouteStep(maneuver = ManeuverKind.ARRIVE, distanceM = 101.88)
    private val steps = listOf(depart, turn, arrive)

    @Test
    fun `start fix announces the departure once`() {
        val guidance = RouteGuidance(geometry, steps)

        val first = guidance.update(0.0, 0.0)

        assertEquals(GuidanceEvent.START, first.announcement?.event)
        assertEquals(0, first.announcement?.stepIndex)
        assertEquals(0, first.progress?.currentStepIndex)
        assertFalse(first.progress!!.offRoute)

        repeat(3) {
            assertNull(guidance.update(0.0, 0.0).announcement)
        }
    }

    @Test
    fun `travelled distance and current step follow the polyline`() {
        val guidance = RouteGuidance(geometry, steps)

        val progress = guidance.progressAt(0.0, lonFor(400.0))!!

        assertEquals(400.0, progress.travelledM, 0.05)
        assertEquals(1001.88, progress.totalM, 0.05)
        assertEquals(601.88, progress.remainingM, 0.05)
        assertEquals(0, progress.currentStepIndex)
        assertEquals(1, progress.nextStepIndex)
        assertEquals(400.0, progress.distanceToNextStepM!!, 0.05)
        assertFalse(progress.arrived)
    }

    @Test
    fun `step boundary switches to the next step exactly at its start`() {
        val guidance = RouteGuidance(geometry, steps)

        val before = guidance.progressAt(0.0, lonFor(799.99))!!
        val onBoundary = guidance.progressAt(0.0, lonFor(800.01))!!

        assertEquals(0, before.currentStepIndex)
        assertEquals(1, onBoundary.currentStepIndex)
        assertEquals(2, onBoundary.nextStepIndex)
        assertEquals(100.0, onBoundary.distanceToNextStepM!!, 0.05)
    }

    @Test
    fun `step change is announced once when the turn is reached`() {
        val guidance = RouteGuidance(geometry, steps)
        guidance.update(0.0, 0.0)

        val change = guidance.update(0.0, lonFor(850.0))

        assertEquals(GuidanceEvent.STEP_CHANGE, change.announcement?.event)
        assertEquals(1, change.announcement?.stepIndex)
        assertNull(guidance.update(0.0, lonFor(860.0)).announcement)
    }

    @Test
    fun `warning is announced once at 300 m before the turn`() {
        val guidance = RouteGuidance(geometry, steps)
        guidance.update(0.0, 0.0)

        val tooEarly = guidance.update(0.0, lonFor(499.0))
        val warning = guidance.update(0.0, lonFor(500.05))
        val again = guidance.update(0.0, lonFor(520.0))

        assertNull(tooEarly.announcement)
        assertEquals(GuidanceEvent.APPROACHING, warning.announcement?.event)
        assertEquals(1, warning.announcement?.stepIndex)
        assertNull(again.announcement)
    }

    @Test
    fun `warning is followed by the step change and never repeats`() {
        val guidance = RouteGuidance(geometry, steps)
        guidance.update(0.0, 0.0)
        assertEquals(GuidanceEvent.APPROACHING, guidance.update(0.0, lonFor(520.0)).announcement?.event)

        val change = guidance.update(0.0, lonFor(850.0))

        assertEquals(GuidanceEvent.STEP_CHANGE, change.announcement?.event)
        assertEquals(1, change.announcement?.stepIndex)
        assertNull(guidance.update(0.0, lonFor(850.0)).announcement)
    }

    @Test
    fun `arrival is announced once and ends the guidance`() {
        val guidance = RouteGuidance(geometry, steps)
        guidance.update(0.0, 0.0)

        val arrived = guidance.update(0.0, lonFor(990.0))

        assertEquals(GuidanceEvent.ARRIVAL, arrived.announcement?.event)
        assertEquals(2, arrived.announcement?.stepIndex)
        assertTrue(arrived.progress!!.arrived)
        assertEquals(11.88, arrived.progress.remainingM, 0.05)

        assertNull(guidance.update(0.0, lonFor(1_001.88)).announcement)
        assertNull(guidance.update(0.0, 0.009).announcement)
    }

    @Test
    fun `arrive step is never announced as a step change or a warning`() {
        val guidance = RouteGuidance(geometry, steps)
        guidance.update(0.0, 0.0)

        // 850 m: the turn step becomes current, the arrival step 50 m ahead is not warned.
        assertEquals(GuidanceEvent.STEP_CHANGE, guidance.update(0.0, lonFor(850.0)).announcement?.event)
        assertNull(guidance.update(0.0, lonFor(860.0)).announcement)
        assertNull(guidance.update(0.0, lonFor(890.0)).announcement)
    }

    @Test
    fun `off route fixes announce nothing and consume nothing`() {
        val guidance = RouteGuidance(geometry, steps)

        // 111 m north of the line, past the 100 m corridor.
        val offRoute = guidance.update(0.001, lonFor(400.0))

        assertTrue(offRoute.progress!!.offRoute)
        assertNull(offRoute.announcement)

        // A fix inside the corridor is still on route and announces the departure on return.
        val nearLine = guidance.update(0.0005, lonFor(400.0))
        assertFalse(nearLine.progress!!.offRoute)
        assertEquals(GuidanceEvent.START, nearLine.announcement?.event)
        assertEquals(0, nearLine.announcement?.stepIndex)
    }

    @Test
    fun `route without steps still reports the distance and the arrival`() {
        val guidance = RouteGuidance(geometry, emptyList())

        val progress = guidance.progressAt(0.0, lonFor(400.0))!!

        assertEquals(400.0, progress.travelledM, 0.05)
        assertEquals(-1, progress.currentStepIndex)
        assertEquals(-1, progress.nextStepIndex)
        assertNull(progress.distanceToNextStepM)
        assertNull(guidance.update(0.0, lonFor(400.0)).announcement)

        val arrived = guidance.update(0.0, 0.009)

        assertEquals(GuidanceEvent.ARRIVAL, arrived.announcement?.event)
        assertEquals(-1, arrived.announcement?.stepIndex)
        assertNull(guidance.update(0.0, 0.009).announcement)
    }

    @Test
    fun `geometry without a usable segment yields no progress`() {
        val empty = RouteGuidance(emptyList(), steps)
        val single = RouteGuidance(listOf(point(0.0, 0.0)), steps)

        assertNull(empty.progressAt(0.0, 0.0))
        assertNull(empty.update(0.0, 0.0).announcement)
        assertNull(single.progressAt(0.0, 0.0))
        assertNull(RouteGuidance(geometry, steps).progressAt(Double.NaN, 0.0))
        assertNull(RouteGuidance(geometry, steps).progressAt(0.0, Double.POSITIVE_INFINITY))
    }

    @Test
    fun `travelled distance crosses a corner polyline`() {
        val corner = listOf(point(0.0, 0.0), point(0.0, 0.0045), point(0.001, 0.0045))
        val guidance = RouteGuidance(corner, emptyList())

        // Halfway along the second, northbound leg.
        val progress = guidance.progressAt(0.0005, 0.0045)!!

        assertEquals(556.6, progress.travelledM, 0.1)
        assertEquals(612.26, progress.totalM, 0.1)
        assertFalse(progress.offRoute)
    }

    @Test
    fun `going back does not replay an announced step`() {
        val guidance = RouteGuidance(geometry, steps)
        guidance.update(0.0, 0.0)
        assertEquals(GuidanceEvent.STEP_CHANGE, guidance.update(0.0, lonFor(850.0)).announcement?.event)

        assertNull(guidance.update(0.0, lonFor(100.0)).announcement)
        assertNull(guidance.update(0.0, lonFor(850.0)).announcement)
    }

    @Test
    fun `reset lets the current step be announced again`() {
        val guidance = RouteGuidance(geometry, steps)
        assertEquals(GuidanceEvent.START, guidance.update(0.0, 0.0).announcement?.event)
        assertNull(guidance.update(0.0, 0.0).announcement)

        guidance.reset()

        assertEquals(GuidanceEvent.START, guidance.update(0.0, 0.0).announcement?.event)
    }
}
