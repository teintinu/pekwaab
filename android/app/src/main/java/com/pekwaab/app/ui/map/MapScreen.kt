package com.pekwaab.app.ui.map

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.data.model.Route
import com.pekwaab.app.data.repo.RouteRepository
import com.pekwaab.app.i18n.asString
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.formatDuration
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.ui.route.RouteViewModel
import com.pekwaab.app.util.BoundingBox as PekwaabBoundingBox
import com.pekwaab.app.util.MapTiles
import com.pekwaab.app.util.hasLocationPermission
import org.osmdroid.events.MapListener
import org.osmdroid.events.ScrollEvent
import org.osmdroid.events.ZoomEvent
import org.osmdroid.util.BoundingBox as OsmBoundingBox
import org.osmdroid.util.GeoPoint
import org.osmdroid.views.MapView

/**
 * Real map tab: OSM tiles through osmdroid, route/hazard/traffic overlays, long-press destination
 * and the capped offline download.
 *
 * The camera is kept in the activity-scoped [MapViewModel], so switching tabs restores the exact
 * view; the tile cache is the shared 200 MB `SqlTileWriter` from [com.pekwaab.app.data.map.MapTileCache].
 */
@Composable
fun MapScreen(onOpenRoute: () -> Unit) {
    val container = LocalPekwaab.current
    val mapViewModel: MapViewModel = viewModel(
        factory = remember(container) { MapViewModel.factory(container) },
    )
    val routeViewModel: RouteViewModel = viewModel(
        factory = remember(container) { RouteViewModel.factory(container) },
    )
    val mapState by mapViewModel.state.collectAsStateWithLifecycle()
    val plan by routeViewModel.plan.collectAsStateWithLifecycle()
    val hazards by container.hazardsRepository.snapshot.collectAsStateWithLifecycle()
    val traffic by container.trafficRepository.snapshot.collectAsStateWithLifecycle()
    val online by container.connectivity.online.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current

    var mapView by remember { mutableStateOf<MapView?>(null) }
    var viewport by remember { mutableStateOf<PekwaabBoundingBox?>(null) }
    val overlay = remember {
        PekwaabMapOverlay { lat, lon -> mapViewModel.setDestination(lat, lon) }
    }

    val route = plan.plan?.route
    val routeBox = remember(route) { offlineRouteBox(route) }
    val hazardMarkers = remember(hazards.hazards) {
        hazards.hazards.map { MapMarker(it.lat, it.lon, MapPalette.hazard(it.kind)) }
    }
    val trafficMarkers = remember(traffic.incidents) {
        traffic.incidents.map {
            MapMarker(it.lat, it.lon, MapPalette.trafficSeverity(it.severity))
        }
    }
    val routeColor = MaterialTheme.colorScheme.primary.toArgb()
    val missingTileColor =
        if (online) Color.Transparent else MaterialTheme.colorScheme.surfaceVariant
    val renderState = MapRenderState(
        route = route?.geometry.orEmpty(),
        routeColor = routeColor,
        current = mapState.position,
        origin = route?.geometry?.takeIf { it.isNotEmpty() }?.let { geometry ->
            LatLon(
                plan.plan?.originLat ?: geometry.first().lat,
                plan.plan?.originLon ?: geometry.first().lon,
            )
        },
        destination = route?.geometry?.takeIf { it.isNotEmpty() }?.let { geometry ->
            LatLon(
                plan.plan?.destinationLat ?: geometry.last().lat,
                plan.plan?.destinationLon ?: geometry.last().lon,
            )
        },
        pendingDestination = mapState.pendingDestination,
        hazards = hazardMarkers,
        traffic = trafficMarkers,
    )

    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { result ->
        if (result.values.any { it }) {
            mapViewModel.setFollow(true)
            mapViewModel.refreshPosition()
        }
    }

    fun recenter() {
        val view = mapView ?: return
        if (mapState.follow) {
            mapViewModel.setFollow(false)
            return
        }
        val position = mapState.position
        if (position != null) {
            mapViewModel.setFollow(true)
            view.controller.animateTo(GeoPoint(position.lat, position.lon), view.zoomLevelDouble, 350L)
        } else if (context.hasLocationPermission()) {
            mapViewModel.setFollow(true)
            mapViewModel.refreshPosition()
        } else {
            permissionLauncher.launch(
                arrayOf(
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION,
                ),
            )
        }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Box(modifier = Modifier.fillMaxWidth().weight(3f)) {
            AndroidView(
                modifier = Modifier.fillMaxSize(),
                factory = { viewContext ->
                    val start = mapState.camera
                        ?: MapCamera(RouteRepository.DEFAULT_LAT, RouteRepository.DEFAULT_LON, 15.0)
                    MapView(viewContext, container.mapTileCache.newProvider(viewContext)).apply {
                        setMultiTouchControls(true)
                        setTilesScaledToDpi(true)
                        minZoomLevel = 3.0
                        maxZoomLevel = 18.0
                        setUseDataConnection(online)
                        overlayManager.tilesOverlay.setLoadingBackgroundColor(missingTileColor.toArgb())
                        overlays.add(overlay)
                        controller.setZoom(start.zoom)
                        controller.setCenter(GeoPoint(start.lat, start.lon))
                        addOnFirstLayoutListener { _, _, _, _, _ ->
                            updateViewport(this) { viewport = it }
                        }
                        addMapListener(object : MapListener {
                            override fun onScroll(event: ScrollEvent): Boolean {
                                updateViewport(event.source) { viewport = it }
                                return false
                            }

                            override fun onZoom(event: ZoomEvent): Boolean {
                                updateViewport(event.source) { viewport = it }
                                return false
                            }
                        })
                        mapView = this
                    }
                },
                update = { view ->
                    view.setUseDataConnection(online)
                    view.overlayManager.tilesOverlay.setLoadingBackgroundColor(missingTileColor.toArgb())
                    overlay.renderState = renderState
                    view.invalidate()
                },
            )

            Column(
                modifier = Modifier.align(Alignment.TopStart).padding(12.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                if (!online) {
                    Surface(
                        color = MaterialTheme.colorScheme.errorContainer,
                        shape = RoundedCornerShape(10.dp),
                    ) {
                        Column(modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp)) {
                            Text(
                                stringResource(R.string.map_offline_badge),
                                style = MaterialTheme.typography.labelLarge,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                            Text(
                                stringResource(R.string.map_offline_note),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                        }
                    }
                }
            }

            Surface(
                modifier = Modifier.align(Alignment.BottomStart).padding(8.dp),
                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.86f),
                shape = RoundedCornerShape(6.dp),
            ) {
                Text(
                    stringResource(R.string.map_attribution),
                    modifier = Modifier.padding(horizontal = 6.dp, vertical = 3.dp),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurface,
                )
            }

            Surface(
                modifier = Modifier.align(Alignment.BottomEnd).padding(12.dp),
                shape = CircleShape,
                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.94f),
                shadowElevation = 4.dp,
            ) {
                IconButton(onClick = ::recenter) {
                    Icon(
                        painterResource(R.drawable.ic_map_recenter),
                        contentDescription = stringResource(
                            if (mapState.follow) R.string.map_follow_stop else R.string.map_recenter,
                        ),
                        tint = if (mapState.follow) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.onSurface
                        },
                    )
                }
            }
        }

        MapPanel(
            modifier = Modifier.fillMaxWidth().weight(2f, fill = false),
            planRoute = route,
            routeFromCache = plan.fromCache,
            routeCachedAtMs = plan.cachedAtMs,
            overlayFromCache = hazards.fromCache || traffic.fromCache,
            pendingDestination = mapState.pendingDestination,
            download = mapState.download,
            cachedTiles = mapState.cachedTiles,
            canDownload = online && !mapState.download.running && (routeBox ?: viewport) != null,
            routeDownload = routeBox != null,
            onPlanDestination = {
                val destination = mapState.pendingDestination
                if (destination != null) {
                    routeViewModel.planTo(destination.lat, destination.lon)
                    mapViewModel.clearDestination()
                    onOpenRoute()
                }
            },
            onClearDestination = mapViewModel::clearDestination,
            onOpenRoute = onOpenRoute,
            onDownload = {
                val box = routeBox ?: viewport
                if (box != null) mapViewModel.downloadFor(box)
            },
            canDownloadArea = online && !mapState.download.running && viewport != null,
            onDownloadArea = { viewport?.let(mapViewModel::downloadFor) },
        )
    }

    LaunchedEffect(mapView, mapState.follow, mapState.position) {
        val view = mapView ?: return@LaunchedEffect
        if (!mapState.follow) return@LaunchedEffect
        val position = mapState.position ?: return@LaunchedEffect
        view.controller.animateTo(GeoPoint(position.lat, position.lon), view.zoomLevelDouble, 350L)
    }

    var initialCameraApplied by remember { mutableStateOf(mapState.camera != null) }
    LaunchedEffect(mapView, plan.plan?.savedAtMs, mapState.position) {
        val view = mapView ?: return@LaunchedEffect
        if (initialCameraApplied) return@LaunchedEffect
        val routeGeometry = plan.plan?.route?.geometry.orEmpty()
        val box = MapTiles.boundingBoxOf(routeGeometry)
        if (box != null && routeGeometry.size >= 2) {
            view.zoomToBoundingBox(box.toOsmBoundingBox(), true, 80)
            initialCameraApplied = true
        } else {
            val position = mapState.position ?: return@LaunchedEffect
            view.controller.setZoom(15.0)
            view.controller.setCenter(GeoPoint(position.lat, position.lon))
            initialCameraApplied = true
        }
    }

    DisposableEffect(mapView, lifecycleOwner) {
        val view = mapView
        if (view == null) {
            onDispose { }
        } else {
            fun persistCamera() {
                val center = view.mapCenter
                mapViewModel.saveCamera(center.latitude, center.longitude, view.zoomLevelDouble)
            }
            val observer = LifecycleEventObserver { _, event ->
                when (event) {
                    Lifecycle.Event.ON_RESUME -> view.onResume()
                    Lifecycle.Event.ON_PAUSE -> {
                        persistCamera()
                        view.onPause()
                    }
                    else -> Unit
                }
            }
            lifecycleOwner.lifecycle.addObserver(observer)
            if (lifecycleOwner.lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED)) {
                view.onResume()
            }
            onDispose {
                lifecycleOwner.lifecycle.removeObserver(observer)
                persistCamera()
                view.onPause()
                view.onDetach()
            }
        }
    }
}

private fun updateViewport(view: MapView, onChanged: (PekwaabBoundingBox) -> Unit) {
    val box = runCatching { view.boundingBox }.getOrNull() ?: return
    onChanged(
        PekwaabBoundingBox(
            minLon = box.lonWest,
            minLat = box.latSouth,
            maxLon = box.lonEast,
            maxLat = box.latNorth,
        ),
    )
}

private fun offlineRouteBox(route: Route?): PekwaabBoundingBox? =
    route?.let { MapTiles.boundingBoxOf(it.geometry) }
        ?.paddedByMeters(RouteRepository.ROUTE_CORRIDOR_M)

private fun PekwaabBoundingBox.toOsmBoundingBox(): OsmBoundingBox =
    OsmBoundingBox(maxLat, maxLon, minLat, minLon)

@Composable
private fun MapPanel(
    modifier: Modifier = Modifier,
    planRoute: Route?,
    routeFromCache: Boolean,
    routeCachedAtMs: Long?,
    overlayFromCache: Boolean,
    pendingDestination: LatLon?,
    download: MapDownloadState,
    cachedTiles: Long?,
    canDownload: Boolean,
    routeDownload: Boolean,
    onPlanDestination: () -> Unit,
    onClearDestination: () -> Unit,
    onOpenRoute: () -> Unit,
    onDownload: () -> Unit,
    canDownloadArea: Boolean,
    onDownloadArea: () -> Unit,
) {
    Surface(modifier = modifier, tonalElevation = 3.dp) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 310.dp)
                .verticalScroll(rememberScrollState())
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (pendingDestination != null) {
                Text(
                    stringResource(
                        R.string.map_destination,
                        stringResource(
                            R.string.route_coordinates,
                            formatNumber(pendingDestination.lat, 5),
                            formatNumber(pendingDestination.lon, 5),
                        ),
                    ),
                    style = MaterialTheme.typography.titleSmall,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = onPlanDestination) {
                        Text(stringResource(R.string.map_plan_here))
                    }
                    TextButton(onClick = onClearDestination) {
                        Text(stringResource(R.string.map_clear_destination))
                    }
                }
            } else if (planRoute != null) {
                Text(
                    stringResource(
                        R.string.map_route_line,
                        formatDistance(planRoute.distanceM),
                        formatDuration(planRoute.durationS),
                    ),
                    style = MaterialTheme.typography.titleSmall,
                )
                TextButton(onClick = onOpenRoute) {
                    Text(stringResource(R.string.map_open_route))
                }
                if (routeFromCache) {
                    Text(
                        routeCachedAtMs?.let {
                            stringResource(
                                R.string.cached_badge,
                                stringResource(R.string.route_cached),
                                formatClock(it),
                            )
                        } ?: stringResource(R.string.route_cached),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.secondary,
                    )
                }
            } else {
                Text(
                    stringResource(R.string.map_no_route),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }

            if (overlayFromCache) {
                Text(
                    stringResource(R.string.map_overlay_cached),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.secondary,
                )
            }

            Text(
                stringResource(R.string.map_long_press_hint),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )

            HorizontalDivider()

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        stringResource(
                            if (routeDownload) R.string.map_download_route else R.string.map_download_area,
                        ),
                        style = MaterialTheme.typography.titleSmall,
                    )
                    Text(
                        stringResource(
                            R.string.map_tile_cap,
                            MapTiles.MIN_ZOOM,
                            MapTiles.MAX_ZOOM,
                            MapTiles.TILE_CAP,
                        ),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Button(onClick = onDownload, enabled = canDownload) {
                    Icon(
                        painterResource(R.drawable.ic_map_download),
                        contentDescription = null,
                    )
                    Text(stringResource(R.string.map_download), modifier = Modifier.padding(start = 6.dp))
                }
            }
            if (routeDownload) {
                TextButton(onClick = onDownloadArea, enabled = canDownloadArea) {
                    Text(stringResource(R.string.map_download_viewport))
                }
            }

            if (download.running) {
                LinearProgressIndicator(
                    progress = {
                        if (download.total <= 0) 0f
                        else download.done.toFloat() / download.total.toFloat()
                    },
                    modifier = Modifier.fillMaxWidth(),
                )
                Text(
                    pluralStringResource(
                        R.plurals.map_download_progress,
                        download.total,
                        download.done,
                        download.total,
                        download.zoom ?: MapTiles.MIN_ZOOM,
                    ),
                    style = MaterialTheme.typography.bodySmall,
                )
            }

            download.message?.let { message ->
                Text(
                    message.asString(),
                    style = MaterialTheme.typography.bodySmall,
                    color = if (download.capped) {
                        MaterialTheme.colorScheme.error
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                )
            }
            download.error?.let { error ->
                Text(
                    error.asString(),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.error,
                )
            }
            if (cachedTiles != null && cachedTiles > 0) {
                Text(
                    pluralStringResource(
                        R.plurals.map_cached_tiles,
                        cachedTiles.coerceAtMost(Int.MAX_VALUE.toLong()).toInt(),
                        cachedTiles,
                    ),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}
