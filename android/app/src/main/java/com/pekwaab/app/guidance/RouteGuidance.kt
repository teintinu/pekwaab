package com.pekwaab.app.guidance

import com.pekwaab.app.data.model.ManeuverKind
import com.pekwaab.app.data.model.RouteStep
import com.pekwaab.app.data.model.TripPoint
import com.pekwaab.app.util.Geo
import kotlin.math.cos
import kotlin.math.hypot

/** Kind of spoken event the guidance decides on. */
enum class GuidanceEvent {
    /** The first instruction of the route, spoken when guidance starts. */
    START,

    /** The driver entered a new step, i.e. completed the previous maneuver. */
    STEP_CHANGE,

    /** [RouteGuidance.DEFAULT_WARNING_M] before the next maneuver. */
    APPROACHING,

    /** The destination was reached. Spoken once and ends the guidance announcements. */
    ARRIVAL,
}

/** One decision of [RouteGuidance]: which event happens and on which step of the route. */
data class GuidanceAnnouncement(
    val event: GuidanceEvent,
    val stepIndex: Int,
)

/** Where the driver is along the planned route, computed from the current GPS fix. */
data class GuidanceProgress(
    /** Distance travelled along the route polyline, in metres. */
    val travelledM: Double,
    /** Total length of the route polyline, in metres. */
    val totalM: Double,
    /** Distance still to drive along the polyline, in metres. */
    val remainingM: Double,
    /** Index into the route steps the driver is on, or `-1` when the route has no usable steps. */
    val currentStepIndex: Int,
    /** Index of the step the current step leads to, or `-1` at the last step. */
    val nextStepIndex: Int,
    /** Distance to the start of [nextStepIndex], or `null` at the last step. */
    val distanceToNextStepM: Double?,
    /** The fix is farther than [RouteGuidance.DEFAULT_OFF_ROUTE_M] from the polyline. */
    val offRoute: Boolean,
    /** The remaining distance is within [RouteGuidance.DEFAULT_ARRIVAL_M]. */
    val arrived: Boolean,
)

/** Result of feeding one fix into [RouteGuidance]. */
data class GuidanceUpdate(
    val progress: GuidanceProgress?,
    val announcement: GuidanceAnnouncement?,
)

/**
 * Turn-by-turn progress and announcement decisions for a planned route.
 *
 * The class is plain Kotlin (no Android APIs, no clock): [progressAt] projects the current position
 * onto the route polyline and converts that into a travelled distance and a step index, and [update]
 * additionally applies the no-repeat rules. It is therefore unit tested on the JVM with synthetic
 * routes.
 *
 * Announcement rules:
 * * the first step is announced once, when guidance starts ([GuidanceEvent.START]);
 * * every step is announced once when it becomes current ([GuidanceEvent.STEP_CHANGE]);
 * * every step is announced once at most [DEFAULT_WARNING_M] before it becomes current
 *   ([GuidanceEvent.APPROACHING]);
 * * the arrival is announced once, then nothing else is spoken;
 * * the step that carries the `ARRIVE` maneuver is not announced as a step change or a warning: the
 *   arrival event covers it;
 * * an off-route fix produces no announcement and does not change what was already spoken.
 *
 * [update] returns at most one announcement per fix. When two events are due at the same time the
 * more important one wins (arrival, then step change, then the warning) and the other is emitted on
 * the next fix, so an event is never dropped or repeated.
 */
class RouteGuidance(
    private val geometry: List<TripPoint>,
    private val steps: List<RouteStep>,
    private val offRouteM: Double = DEFAULT_OFF_ROUTE_M,
    private val warningM: Double = DEFAULT_WARNING_M,
    private val arrivalM: Double = DEFAULT_ARRIVAL_M,
) {

    /** A polyline segment in a local equirectangular frame; metre lengths, not degrees. */
    private class Segment(
        val aLat: Double,
        val aLon: Double,
        val bLat: Double,
        val bLon: Double,
        val cosLat: Double,
        val startM: Double,
        val lengthM: Double,
    ) {
        /** Returns the distance along this segment and the distance from the fix to it. */
        fun project(lat: Double, lon: Double): Pair<Double, Double> {
            val x = (lon - aLon) * cosLat * Geo.METERS_PER_DEGREE_LAT
            val y = (lat - aLat) * Geo.METERS_PER_DEGREE_LAT
            val bx = (bLon - aLon) * cosLat * Geo.METERS_PER_DEGREE_LAT
            val by = (bLat - aLat) * Geo.METERS_PER_DEGREE_LAT
            val lengthSquared = bx * bx + by * by
            val t = if (lengthSquared <= 0.0) 0.0 else ((x * bx + y * by) / lengthSquared).coerceIn(0.0, 1.0)
            val dx = x - t * bx
            val dy = y - t * by
            return (startM + t * lengthM) to hypot(dx, dy)
        }
    }

    private val segments: List<Segment>
    private val totalM: Double
    /** Start distance of every step, non-decreasing even if the provider sent negative lengths. */
    private val stepStarts: DoubleArray

    private val announcedSteps = mutableSetOf<Int>()
    private val warnedSteps = mutableSetOf<Int>()
    private var arrivalAnnounced = false

    init {
        val built = ArrayList<Segment>(maxOf(0, geometry.size - 1))
        var cumulative = 0.0
        for (index in 0 until geometry.size - 1) {
            val a = geometry[index]
            val b = geometry[index + 1]
            if (!a.isValid() || !b.isValid()) continue
            val cosLat = cos(Math.toRadians((a.lat + b.lat) / 2.0)).coerceAtLeast(0.01)
            val lengthM = hypot(
                (b.lon - a.lon) * cosLat * Geo.METERS_PER_DEGREE_LAT,
                (b.lat - a.lat) * Geo.METERS_PER_DEGREE_LAT,
            )
            built += Segment(a.lat, a.lon, b.lat, b.lon, cosLat, cumulative, lengthM)
            cumulative += lengthM
        }
        segments = built
        totalM = cumulative
        stepStarts = DoubleArray(steps.size)
        var stepCumulative = 0.0
        steps.forEachIndexed { index, step ->
            stepStarts[index] = stepCumulative
            stepCumulative += if (step.distanceM.isFinite()) step.distanceM.coerceAtLeast(0.0) else 0.0
        }
    }

    /** Forgets every announcement made so far; the next [update] announces the current step again. */
    fun reset() {
        announcedSteps.clear()
        warnedSteps.clear()
        arrivalAnnounced = false
    }

    /**
     * Projects [lat]/[lon] onto the polyline and describes the position along the route.
     *
     * Returns `null` when the route has no usable geometry or the fix is not a finite coordinate.
     * The projection is a nearest-segment search; the polyline is not resampled, so the travelled
     * distance is exact at the vertices and linear inside a segment.
     */
    fun progressAt(lat: Double, lon: Double): GuidanceProgress? {
        if (segments.isEmpty() || totalM <= 0.0) return null
        if (!lat.isFinite() || !lon.isFinite() || lat !in -90.0..90.0 || lon !in -180.0..180.0) return null
        var bestAlong = 0.0
        var bestDistance = Double.MAX_VALUE
        segments.forEach { segment ->
            val (along, distance) = segment.project(lat, lon)
            if (distance < bestDistance) {
                bestDistance = distance
                bestAlong = along
            }
        }
        val travelled = bestAlong.coerceIn(0.0, totalM)
        val remaining = (totalM - travelled).coerceAtLeast(0.0)
        val current = stepIndexAt(travelled)
        val next = if (current in steps.indices && current < steps.lastIndex) current + 1 else -1
        return GuidanceProgress(
            travelledM = travelled,
            totalM = totalM,
            remainingM = remaining,
            currentStepIndex = current,
            nextStepIndex = next,
            distanceToNextStepM = if (next >= 0) (stepStarts[next] - travelled).coerceAtLeast(0.0) else null,
            offRoute = bestDistance > offRouteM,
            arrived = remaining <= arrivalM,
        )
    }

    /**
     * Consumes one fix: returns the progress and the announcement it triggers, if any.
     *
     * Consecutive calls with the same or a stationary position never repeat an announcement.
     */
    fun update(lat: Double, lon: Double): GuidanceUpdate {
        val progress = progressAt(lat, lon) ?: return GuidanceUpdate(null, null)
        if (progress.offRoute || arrivalAnnounced) return GuidanceUpdate(progress, null)
        val announcement = nextAnnouncement(progress) ?: return GuidanceUpdate(progress, null)
        when (announcement.event) {
            GuidanceEvent.ARRIVAL -> arrivalAnnounced = true
            GuidanceEvent.START, GuidanceEvent.STEP_CHANGE -> announcedSteps += announcement.stepIndex
            GuidanceEvent.APPROACHING -> warnedSteps += announcement.stepIndex
        }
        return GuidanceUpdate(progress, announcement)
    }

    private fun nextAnnouncement(progress: GuidanceProgress): GuidanceAnnouncement? {
        if (progress.arrived) {
            return GuidanceAnnouncement(GuidanceEvent.ARRIVAL, steps.lastIndex)
        }
        val current = progress.currentStepIndex
        if (current in steps.indices && current !in announcedSteps && steps[current].maneuver != ManeuverKind.ARRIVE) {
            val event = if (announcedSteps.isEmpty()) GuidanceEvent.START else GuidanceEvent.STEP_CHANGE
            return GuidanceAnnouncement(event, current)
        }
        val next = progress.nextStepIndex
        val distance = progress.distanceToNextStepM
        if (next in steps.indices && next !in warnedSteps && next !in announcedSteps &&
            steps[next].maneuver != ManeuverKind.ARRIVE && distance != null && distance > 0.0 && distance <= warningM
        ) {
            return GuidanceAnnouncement(GuidanceEvent.APPROACHING, next)
        }
        return null
    }

    /** Largest step whose start was already reached; `-1` when the route has no steps. */
    private fun stepIndexAt(travelledM: Double): Int {
        if (steps.isEmpty()) return -1
        var index = 0
        for (step in steps.indices) {
            if (stepStarts[step] <= travelledM) index = step else break
        }
        return index
    }

    private fun TripPoint.isValid(): Boolean =
        lat.isFinite() && lon.isFinite() && lat in -90.0..90.0 && lon in -180.0..180.0

    companion object {
        /** Distance before a maneuver at which the warning is spoken. */
        const val DEFAULT_WARNING_M = 300.0

        /** A fix farther than this from the polyline is treated as off route. */
        const val DEFAULT_OFF_ROUTE_M = 100.0

        /** Remaining distance below which the destination counts as reached. */
        const val DEFAULT_ARRIVAL_M = 25.0
    }
}
