package com.pekwaab.app.ui.map

import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Point
import android.view.MotionEvent
import com.pekwaab.app.data.model.TripPoint
import org.osmdroid.util.GeoPoint
import org.osmdroid.views.MapView
import org.osmdroid.views.overlay.Overlay

/** A coloured map marker passed from the Compose state to the drawing overlay. */
data class MapMarker(val lat: Double, val lon: Double, val color: Int)

/** Everything the map overlay draws for one frame. */
data class MapRenderState(
    val route: List<TripPoint> = emptyList(),
    val routeColor: Int = 0xFF2E7D32.toInt(),
    val current: LatLon? = null,
    val origin: LatLon? = null,
    val destination: LatLon? = null,
    val pendingDestination: LatLon? = null,
    val hazards: List<MapMarker> = emptyList(),
    val traffic: List<MapMarker> = emptyList(),
)

/**
 * Draws the route polyline, waypoints, current fix, hazards and traffic directly on the osmdroid
 * canvas, and turns a long-press into a destination. A single overlay keeps redraws cheap: the map
 * is invalidated when the Compose state changes, and no bitmap marker resources are needed.
 */
class PekwaabMapOverlay(
    private val onLongPress: (lat: Double, lon: Double) -> Unit,
) : Overlay() {

    var renderState: MapRenderState = MapRenderState()

    private val routePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val fillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val strokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val path = Path()
    private val pixel = Point()
    private val geoPoint = GeoPoint(0.0, 0.0)

    override fun draw(canvas: Canvas, mapView: MapView, shadow: Boolean) {
        if (shadow) return
        val projection = mapView.projection
        val density = mapView.resources.displayMetrics.density
        val state = renderState

        if (state.route.size >= 2) {
            routePaint.color = state.routeColor
            routePaint.strokeWidth = 5f * density
            path.reset()
            state.route.forEachIndexed { index, point ->
                geoPoint.setCoords(point.lat, point.lon)
                projection.toPixels(geoPoint, pixel)
                if (index == 0) {
                    path.moveTo(pixel.x.toFloat(), pixel.y.toFloat())
                } else {
                    path.lineTo(pixel.x.toFloat(), pixel.y.toFloat())
                }
            }
            canvas.drawPath(path, routePaint)
        }

        state.traffic.forEach { marker ->
            project(projection, marker) { x, y ->
                drawDiamond(canvas, x, y, 5f * density, marker.color, density)
            }
        }
        state.hazards.forEach { marker ->
            project(projection, marker) { x, y ->
                drawDot(canvas, x, y, 4.5f * density, marker.color, density)
            }
        }
        state.origin?.let { marker ->
            project(projection, marker) { x, y ->
                drawRing(canvas, x, y, 5f * density, state.routeColor, density)
            }
        }
        state.destination?.let { marker ->
            project(projection, marker) { x, y ->
                drawDot(canvas, x, y, 6.5f * density, state.routeColor, density)
            }
        }
        state.pendingDestination?.let { marker ->
            project(projection, marker) { x, y ->
                drawCrosshair(canvas, x, y, 9f * density, density)
            }
        }
        state.current?.let { marker ->
            project(projection, marker) { x, y ->
                fillPaint.color = 0x332196F3
                canvas.drawCircle(x, y, 14f * density, fillPaint)
                drawDot(canvas, x, y, 7f * density, 0xFF2196F3.toInt(), density)
            }
        }
    }

    override fun onLongPress(e: MotionEvent, mapView: MapView): Boolean {
        val point = mapView.projection.fromPixels(e.x.toInt(), e.y.toInt())
        onLongPress(point.latitude, point.longitude)
        return true
    }

    private fun project(
        projection: org.osmdroid.views.Projection,
        marker: MapMarker,
        block: (Float, Float) -> Unit,
    ) {
        geoPoint.setCoords(marker.lat, marker.lon)
        projection.toPixels(geoPoint, pixel)
        block(pixel.x.toFloat(), pixel.y.toFloat())
    }

    private fun project(
        projection: org.osmdroid.views.Projection,
        marker: LatLon,
        block: (Float, Float) -> Unit,
    ) {
        geoPoint.setCoords(marker.lat, marker.lon)
        projection.toPixels(geoPoint, pixel)
        block(pixel.x.toFloat(), pixel.y.toFloat())
    }

    private fun drawDot(canvas: Canvas, x: Float, y: Float, radius: Float, color: Int, density: Float) {
        fillPaint.color = Color.WHITE
        canvas.drawCircle(x, y, radius + 1.5f * density, fillPaint)
        fillPaint.color = color
        canvas.drawCircle(x, y, radius, fillPaint)
    }

    private fun drawRing(canvas: Canvas, x: Float, y: Float, radius: Float, color: Int, density: Float) {
        strokePaint.color = Color.WHITE
        strokePaint.strokeWidth = 4f * density
        canvas.drawCircle(x, y, radius, strokePaint)
        strokePaint.color = color
        strokePaint.strokeWidth = 2.5f * density
        canvas.drawCircle(x, y, radius, strokePaint)
    }

    private fun drawDiamond(canvas: Canvas, x: Float, y: Float, radius: Float, color: Int, density: Float) {
        path.reset()
        path.moveTo(x, y - radius)
        path.lineTo(x + radius, y)
        path.lineTo(x, y + radius)
        path.lineTo(x - radius, y)
        path.close()
        fillPaint.color = color
        canvas.drawPath(path, fillPaint)
        strokePaint.color = Color.WHITE
        strokePaint.strokeWidth = 1.5f * density
        canvas.drawPath(path, strokePaint)
    }

    private fun drawCrosshair(canvas: Canvas, x: Float, y: Float, radius: Float, density: Float) {
        strokePaint.color = 0xFFFF8F00.toInt()
        strokePaint.strokeWidth = 2.5f * density
        canvas.drawCircle(x, y, radius, strokePaint)
        canvas.drawLine(x - radius, y, x + radius, y, strokePaint)
        canvas.drawLine(x, y - radius, x, y + radius, strokePaint)
    }
}
