package com.pekwaab.app.ui.route

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowForward
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Place
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.ShoppingCart
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.data.model.ChargingPlan
import com.pekwaab.app.data.model.ManeuverKind
import com.pekwaab.app.data.model.Place
import com.pekwaab.app.data.model.PlaceKind
import com.pekwaab.app.data.model.Route
import com.pekwaab.app.data.model.RouteStep
import com.pekwaab.app.data.model.TrafficIncident
import com.pekwaab.app.data.model.TrafficKind
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.data.model.TripPoint
import com.pekwaab.app.data.model.TurnModifier
import com.pekwaab.app.data.repo.RoutePlanSnapshot
import com.pekwaab.app.data.repo.TrafficSnapshot
import com.pekwaab.app.guidance.GuidanceSpeaker
import com.pekwaab.app.guidance.RouteInstructions
import com.pekwaab.app.i18n.asString
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatAge
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.formatDuration
import com.pekwaab.app.ui.formatEta
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.ui.labelRes
import com.pekwaab.app.util.RouteGeometry
import com.pekwaab.app.util.hasLocationPermission
import kotlin.math.cos

/**
 * Route planner: destination search or manual coordinates, route/energy/charging summary and nearby
 * traffic. The last plan is served from Room, with a Cached badge, when the API is unreachable.
 *
 * This tab keeps a light schematic in a Compose `Canvas`; the Map tab shows the real osmdroid map.
 */
@Composable
fun RouteScreen() {
    val container = LocalPekwaab.current
    val viewModel: RouteViewModel = viewModel(
        factory = remember(container) { RouteViewModel.factory(container) },
    )
    val state by viewModel.state.collectAsStateWithLifecycle()
    val plan by viewModel.plan.collectAsStateWithLifecycle()
    val traffic by viewModel.trafficSnapshot.collectAsStateWithLifecycle()
    val guidance by viewModel.guidance.collectAsStateWithLifecycle()

    val context = LocalContext.current
    val speaker = remember { GuidanceSpeaker(context) }
    var voiceError by remember { mutableStateOf<String?>(null) }

    val locationPermissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { granted ->
        if (granted.values.any { it }) {
            speaker.start()
            viewModel.startGuidance()
        } else {
            voiceError = context.getString(R.string.route_guidance_permission)
        }
    }

    // Guidance never outlives the screen: leaving the tab stops the GPS updates and the engine.
    DisposableEffect(speaker) {
        speaker.onUnavailable = { voiceError = context.getString(R.string.route_guidance_unavailable) }
        onDispose {
            speaker.onUnavailable = {}
            viewModel.stopGuidance()
            speaker.destroy()
        }
    }

    // Each new instruction is spoken exactly once: the id only changes when RouteGuidance decides.
    val announcement = guidance.announcement?.asString().orEmpty()
    LaunchedEffect(guidance.announcementId) {
        if (guidance.announcementId > 0L && announcement.isNotBlank()) {
            speaker.speak(announcement)
        }
    }
    LaunchedEffect(guidance.active) {
        if (!guidance.active) speaker.stop()
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.route_title), style = MaterialTheme.typography.headlineMedium)
        Text(
            stringResource(R.string.route_subtitle),
            style = MaterialTheme.typography.bodyMedium,
        )

        OriginCard(
            state = state,
            onUseCurrentPosition = viewModel::useCurrentPosition,
        )

        DestinationCard(
            state = state,
            onQueryChange = viewModel::onQueryChange,
            onPickPlace = viewModel::onPickPlace,
            onManualModeChange = viewModel::setManualMode,
            onManualLatChange = viewModel::onManualLatChange,
            onManualLonChange = viewModel::onManualLonChange,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(
                onClick = viewModel::planRoute,
                enabled = !plan.planning,
                modifier = Modifier.weight(1f),
            ) {
                Text(
                    stringResource(
                        if (plan.planning) R.string.state_planning else R.string.route_plan,
                    ),
                )
            }
            OutlinedButton(
                onClick = viewModel::clearRoute,
                enabled = plan.plan != null || state.query.isNotBlank() || state.manualLat.isNotBlank(),
            ) {
                Text(stringResource(R.string.route_clear))
            }
        }

        if (plan.planning) {
            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
        }

        state.message?.asString()?.let { message ->
            Text(message, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
        }
        plan.error?.asString()?.let { error ->
            Text(error, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
        }

        if (plan.fromCache) {
            CachedBadge(stringResource(R.string.route_cached), plan.cachedAtMs)
        }

        RouteSummaryCard(plan = plan)

        plan.plan?.route?.let { route ->
            DirectionsCard(
                route = route,
                guidance = guidance,
                voiceError = voiceError,
                onStart = {
                    if (context.hasLocationPermission()) {
                        voiceError = null
                        speaker.start()
                        viewModel.startGuidance()
                    } else {
                        locationPermissionLauncher.launch(
                            arrayOf(
                                Manifest.permission.ACCESS_FINE_LOCATION,
                                Manifest.permission.ACCESS_COARSE_LOCATION,
                            ),
                        )
                    }
                },
                onStop = viewModel::stopGuidance,
            )
        }

        val estimateError = plan.estimateError?.asString()
        if (estimateError != null) {
            Text(
                estimateError,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.secondary,
            )
        } else {
            EnergyCard(plan.plan?.estimate)
        }

        ChargingCard(
            plan = plan.plan?.charging,
            chargingError = plan.chargingError?.asString(),
        )

        TrafficCard(
            snapshot = traffic,
            refreshing = state.trafficRefreshing,
            error = state.trafficError?.asString(),
            onRefresh = viewModel::refreshTraffic,
        )
    }
}

@Composable
private fun OriginCard(
    state: RouteViewModel.UiState,
    onUseCurrentPosition: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(stringResource(R.string.route_origin), style = MaterialTheme.typography.titleMedium)
            val lat = state.originLat
            val lon = state.originLon
            if (lat != null && lon != null) {
                Text(
                    stringResource(R.string.route_coordinates, formatNumber(lat, 5), formatNumber(lon, 5)),
                    style = MaterialTheme.typography.bodyMedium,
                )
            } else {
                Text(
                    stringResource(R.string.state_locating),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            Text(
                stringResource(
                    if (state.originFromGps) R.string.route_origin_gps else R.string.route_origin_default,
                ),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            TextButton(onClick = onUseCurrentPosition, enabled = !state.locating) {
                Text(
                    stringResource(
                        if (state.locating) R.string.state_locating else R.string.route_use_current_position,
                    ),
                )
            }
        }
    }
}

@Composable
private fun DestinationCard(
    state: RouteViewModel.UiState,
    onQueryChange: (String) -> Unit,
    onPickPlace: (Place) -> Unit,
    onManualModeChange: (Boolean) -> Unit,
    onManualLatChange: (String) -> Unit,
    onManualLonChange: (String) -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(R.string.route_destination), style = MaterialTheme.typography.titleMedium)
            state.selectedPlace?.let { place ->
                Text(
                    stringResource(R.string.route_selected, place.name),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
            OutlinedTextField(
                value = state.query,
                onValueChange = onQueryChange,
                label = { Text(stringResource(R.string.route_search_places)) },
                placeholder = { Text(stringResource(R.string.route_search_hint)) },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            if (state.searching) {
                LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
            }
            state.searchError?.asString()?.let {
                Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
            }
            state.results.forEach { place ->
                PlaceRow(place = place, onClick = { onPickPlace(place) })
            }
            TextButton(onClick = { onManualModeChange(!state.manualMode) }) {
                Text(
                    stringResource(
                        if (state.manualMode) R.string.route_search_by_name else R.string.route_enter_coordinates,
                    ),
                )
            }
            if (state.manualMode) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = state.manualLat,
                        onValueChange = onManualLatChange,
                        label = { Text(stringResource(R.string.route_latitude)) },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                        modifier = Modifier.weight(1f),
                    )
                    OutlinedTextField(
                        value = state.manualLon,
                        onValueChange = onManualLonChange,
                        label = { Text(stringResource(R.string.route_longitude)) },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                        modifier = Modifier.weight(1f),
                    )
                }
                Text(
                    stringResource(R.string.route_coordinate_range),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun PlaceRow(place: Place, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Icon(placeIcon(place.kind), contentDescription = stringResource(place.kind.labelRes()))
        Column(modifier = Modifier.weight(1f)) {
            Text(place.name, style = MaterialTheme.typography.titleSmall)
            Text(
                stringResource(place.kind.labelRes()) + (place.address?.let { " • $it" } ?: ""),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun RouteSummaryCard(plan: RoutePlanSnapshot) {
    val route = plan.plan?.route ?: return
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(stringResource(R.string.route_planned), style = MaterialTheme.typography.titleMedium)
            plan.plan?.destinationLabel?.takeIf { it.isNotBlank() }?.let { label ->
                Text(stringResource(R.string.route_to, label), style = MaterialTheme.typography.bodyMedium)
            }
            Text(
                stringResource(
                    R.string.route_summary,
                    formatDistance(route.distanceM),
                    formatDuration(route.durationS),
                    stringResource(
                        R.string.unit_speed_kmh,
                        formatNumber(RouteGeometry.averageSpeedKmh(route.distanceM, route.durationS)),
                    ),
                ),
                style = MaterialTheme.typography.titleLarge,
                fontWeight = FontWeight.Bold,
            )
            Text(
                stringResource(
                    R.string.route_eta,
                    formatEta(System.currentTimeMillis(), route.durationS),
                ),
                style = MaterialTheme.typography.bodyMedium,
            )
            RouteSchematic(geometry = route.geometry)
            Text(
                pluralStringResource(
                    R.plurals.geometry_points,
                    route.geometry.size,
                    route.geometry.size,
                ),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun RouteSchematic(geometry: List<TripPoint>) {
    val background = MaterialTheme.colorScheme.surfaceVariant
    val routeColor = MaterialTheme.colorScheme.primary
    val startColor = MaterialTheme.colorScheme.secondary
    Canvas(
        modifier = Modifier
            .fillMaxWidth()
            .height(160.dp)
            .background(background, RoundedCornerShape(12.dp)),
    ) {
        drawRoundRect(color = background, cornerRadius = CornerRadius(24f))
        if (geometry.size < 2) return@Canvas
        var minLat = Double.MAX_VALUE
        var minLon = Double.MAX_VALUE
        var maxLat = -Double.MAX_VALUE
        var maxLon = -Double.MAX_VALUE
        geometry.forEach { point ->
            if (point.lat < minLat) minLat = point.lat
            if (point.lat > maxLat) maxLat = point.lat
            if (point.lon < minLon) minLon = point.lon
            if (point.lon > maxLon) maxLon = point.lon
        }
        val lonScale = cos(Math.toRadians((minLat + maxLat) / 2.0)).coerceAtLeast(0.01)
        val xSpan = (maxLon - minLon) * lonScale
        val ySpan = maxLat - minLat
        val span = maxOf(xSpan, ySpan)
        if (span <= 1e-12) return@Canvas
        val innerWidth = size.width - 24f
        val innerHeight = size.height - 24f
        fun position(point: TripPoint): Offset {
            val x = (point.lon - minLon) * lonScale / span + (1.0 - xSpan / span) / 2.0
            val y = 1.0 - ((point.lat - minLat) / span + (1.0 - ySpan / span) / 2.0)
            return Offset(12f + (x * innerWidth).toFloat(), 12f + (y * innerHeight).toFloat())
        }
        val path = Path()
        geometry.forEachIndexed { index, point ->
            val offset = position(point)
            if (index == 0) path.moveTo(offset.x, offset.y) else path.lineTo(offset.x, offset.y)
        }
        drawPath(
            path = path,
            color = routeColor,
            style = Stroke(width = 5f, cap = StrokeCap.Round, join = StrokeJoin.Round),
        )
        drawCircle(color = startColor, radius = 8f, center = position(geometry.first()))
        drawCircle(color = routeColor, radius = 8f, center = position(geometry.last()))
    }
}

@Composable
private fun DirectionsCard(
    route: Route,
    guidance: RouteViewModel.GuidanceUiState,
    voiceError: String?,
    onStart: () -> Unit,
    onStop: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(R.string.route_steps), style = MaterialTheme.typography.titleMedium)
                if (guidance.active) {
                    Text(
                        stringResource(R.string.route_guidance_active),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onStart, enabled = !guidance.active) {
                    Text(stringResource(R.string.route_guidance_start))
                }
                OutlinedButton(onClick = onStop, enabled = guidance.active) {
                    Text(stringResource(R.string.route_guidance_stop))
                }
            }
            voiceError?.let {
                Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
            }
            if (route.steps.isEmpty()) {
                Text(
                    stringResource(R.string.route_steps_empty),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                return@Column
            }
            route.steps.forEachIndexed { index, step ->
                StepRow(step = step, current = guidance.active && index == guidance.currentStepIndex)
                if (index < route.steps.lastIndex) {
                    HorizontalDivider(color = MaterialTheme.colorScheme.surfaceVariant)
                }
            }
        }
    }
}

@Composable
private fun StepRow(step: RouteStep, current: Boolean) {
    val instruction = RouteInstructions.instruction(step).asString()
    val distance = formatDistance(step.distanceM)
    val content = if (current) {
        MaterialTheme.colorScheme.onPrimaryContainer
    } else {
        MaterialTheme.colorScheme.onSurface
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .background(
                if (current) MaterialTheme.colorScheme.primaryContainer else Color.Transparent,
                RoundedCornerShape(8.dp),
            )
            .padding(horizontal = 8.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        StepIcon(step = step, tint = content)
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                instruction,
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = if (current) FontWeight.Bold else FontWeight.Normal,
                color = content,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(distance, style = MaterialTheme.typography.bodySmall, color = content)
                if (current) {
                    Text(
                        stringResource(R.string.route_guidance_current),
                        style = MaterialTheme.typography.labelSmall,
                        color = content,
                    )
                }
            }
        }
    }
}

/** Material icon or rotated Material arrow for one maneuver. */
@Composable
private fun StepIcon(step: RouteStep, tint: Color) {
    val modifier = Modifier.size(24.dp)
    when {
        step.maneuver == ManeuverKind.DEPART ->
            Icon(Icons.Filled.PlayArrow, contentDescription = null, tint = tint, modifier = modifier)

        step.maneuver == ManeuverKind.ARRIVE ->
            Icon(Icons.Filled.Place, contentDescription = null, tint = tint, modifier = modifier)

        step.maneuver == ManeuverKind.ROUNDABOUT ->
            Icon(Icons.Filled.Refresh, contentDescription = null, tint = tint, modifier = modifier)

        step.maneuver == ManeuverKind.UNKNOWN ->
            Icon(Icons.Filled.Info, contentDescription = null, tint = tint, modifier = modifier)

        step.modifier == TurnModifier.U_TURN -> Icon(
            painterResource(R.drawable.ic_maneuver_u_turn),
            contentDescription = null,
            tint = tint,
            modifier = modifier,
        )

        else -> Icon(
            Icons.AutoMirrored.Filled.ArrowForward,
            contentDescription = null,
            tint = tint,
            modifier = modifier.rotate(maneuverRotation(step.modifier)),
        )
    }
}

/** Material's right-pointing arrow rotated to the maneuver direction; straight points up. */
private fun maneuverRotation(modifier: TurnModifier?): Float = when (modifier) {
    TurnModifier.RIGHT -> 0f
    TurnModifier.SLIGHT_RIGHT -> -45f
    TurnModifier.SHARP_RIGHT -> 45f
    TurnModifier.LEFT -> 180f
    TurnModifier.SLIGHT_LEFT -> 225f
    TurnModifier.SHARP_LEFT -> 135f
    TurnModifier.STRAIGHT, null -> -90f
    TurnModifier.U_TURN -> 180f
}

@Composable
private fun EnergyCard(estimate: TripEstimate?) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(stringResource(R.string.route_energy), style = MaterialTheme.typography.titleMedium)
            if (estimate == null) {
                Text(
                    stringResource(R.string.route_energy_empty),
                    style = MaterialTheme.typography.bodyMedium,
                )
                return@Column
            }
            Text(
                stringResource(R.string.unit_energy_wh, formatNumber(estimate.energyWh)),
                style = MaterialTheme.typography.titleLarge,
            )
            estimate.fuelLiters?.let {
                Text(
                    stringResource(
                        R.string.route_fuel,
                        stringResource(R.string.unit_liters, formatNumber(it, 2)),
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            estimate.socAfterPercent?.let {
                Text(
                    stringResource(
                        R.string.route_soc_after,
                        stringResource(R.string.unit_percent, formatNumber(it, 0)),
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            Text(
                stringResource(
                    R.string.route_altitude_gain,
                    stringResource(R.string.unit_distance_m, formatNumber(estimate.altitudeGainM)),
                ),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            HorizontalDivider(modifier = Modifier.padding(vertical = 4.dp))
            Text(
                stringResource(
                    R.string.route_breakdown,
                    stringResource(R.string.unit_energy_wh, formatNumber(estimate.breakdown.rollingWh)),
                    stringResource(R.string.unit_energy_wh, formatNumber(estimate.breakdown.aeroWh)),
                    stringResource(R.string.unit_energy_wh, formatNumber(estimate.breakdown.gradeWh)),
                    stringResource(R.string.unit_energy_wh, formatNumber(estimate.breakdown.auxWh)),
                ),
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
}

@Composable
private fun ChargingCard(plan: ChargingPlan?, chargingError: String?) {
    if (plan == null && chargingError == null) return
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(stringResource(R.string.route_charging), style = MaterialTheme.typography.titleMedium)
            if (chargingError != null) {
                Text(
                    chargingError,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            if (plan == null) return@Column
            Text(
                if (plan.stops.isEmpty()) {
                    stringResource(R.string.route_charging_none)
                } else {
                    pluralStringResource(
                        R.plurals.charging_summary,
                        plan.stops.size,
                        plan.stops.size,
                        formatDuration(plan.totalChargeMinutes * 60.0),
                    )
                },
                style = MaterialTheme.typography.titleSmall,
            )
            if (!plan.feasible) {
                Text(
                    stringResource(R.string.route_charging_infeasible),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.error,
                )
            }
            plan.stops.forEach { stop ->
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Text(stop.station.name, style = MaterialTheme.typography.titleSmall)
                    Text(
                        stringResource(
                            R.string.route_charging_stop,
                            formatDistance(stop.atDistanceM),
                            formatDuration(stop.chargeMinutes * 60.0),
                            stringResource(
                                R.string.unit_percent,
                                formatNumber(stop.arrivalSocPercent, 0),
                            ),
                            stringResource(
                                R.string.unit_percent,
                                formatNumber(stop.departureSocPercent, 0),
                            ),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    val power = stringResource(
                        R.string.unit_power_kw,
                        formatNumber(stop.station.powerKw, 0),
                    )
                    Text(
                        stop.station.available?.let { available ->
                            val total = stop.station.total ?: available
                            pluralStringResource(
                                R.plurals.route_charging_availability,
                                available,
                                power,
                                available,
                                total,
                            )
                        } ?: power,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
private fun TrafficCard(
    snapshot: TrafficSnapshot,
    refreshing: Boolean,
    error: String?,
    onRefresh: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(R.string.route_traffic), style = MaterialTheme.typography.titleMedium)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (refreshing) {
                        Text(
                            stringResource(R.string.state_loading),
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    TextButton(onClick = onRefresh, enabled = !refreshing) {
                        Icon(
                            Icons.Filled.Refresh,
                            contentDescription = stringResource(R.string.route_traffic_refresh),
                        )
                        Text(stringResource(R.string.action_refresh))
                    }
                }
            }
            if (snapshot.fromCache) {
                CachedBadge(stringResource(R.string.route_traffic_cached), snapshot.cachedAtMs)
            }
            error?.let {
                Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
            }
            if (snapshot.incidents.isEmpty()) {
                Text(
                    stringResource(R.string.route_traffic_none),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                return@Column
            }
            snapshot.incidents.forEach { incident ->
                TrafficRow(incident)
            }
        }
    }
}

@Composable
private fun TrafficRow(incident: TrafficIncident) {
    val kindLabel = stringResource(incident.kind.labelRes())
    val reported = stringResource(R.string.route_traffic_reported, formatAge(incident.reportedAtMs))
    val delay = incident.delayS?.let { formatDuration(it.toDouble()) }
    val meta = delay?.let { stringResource(R.string.route_traffic_delay, reported, it) } ?: reported
    val details = if (incident.source.isNotBlank()) {
        stringResource(R.string.route_traffic_source, meta, incident.source)
    } else {
        meta
    }
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Icon(
            trafficIcon(incident.kind),
            contentDescription = kindLabel,
            tint = if (incident.severity >= 3) {
                MaterialTheme.colorScheme.error
            } else {
                MaterialTheme.colorScheme.onSurfaceVariant
            },
        )
        Column(modifier = Modifier.weight(1f)) {
            Text(
                stringResource(R.string.route_traffic_row, kindLabel, incident.severity),
                style = MaterialTheme.typography.titleSmall,
            )
            Text(
                details,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun CachedBadge(label: String, cachedAtMs: Long?) {
    Surface(
        color = MaterialTheme.colorScheme.secondary,
        shape = RoundedCornerShape(8.dp),
    ) {
        Text(
            cachedAtMs?.let { stringResource(R.string.cached_badge, label, formatClock(it)) } ?: label,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSecondary,
        )
    }
}

private fun placeIcon(kind: PlaceKind): ImageVector = when (kind) {
    PlaceKind.FUEL -> Icons.Filled.Build
    PlaceKind.CHARGING -> Icons.Filled.Settings
    PlaceKind.FOOD -> Icons.Filled.ShoppingCart
    PlaceKind.PARKING -> Icons.Filled.Place
    PlaceKind.LODGING -> Icons.Filled.Home
    PlaceKind.SHOP -> Icons.Filled.ShoppingCart
    PlaceKind.ATTRACTION -> Icons.Filled.Star
    PlaceKind.OTHER -> Icons.Filled.Place
}

private fun trafficIcon(kind: TrafficKind): ImageVector = when (kind) {
    TrafficKind.JAM -> Icons.Filled.Warning
    TrafficKind.ACCIDENT -> Icons.Filled.Warning
    TrafficKind.CONSTRUCTION -> Icons.Filled.Build
    TrafficKind.ROAD_CLOSURE -> Icons.Filled.Lock
    TrafficKind.HAZARD -> Icons.Filled.Warning
    TrafficKind.WEATHER -> Icons.Filled.Info
}
