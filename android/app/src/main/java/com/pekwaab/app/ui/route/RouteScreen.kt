package com.pekwaab.app.ui.route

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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Place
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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.data.model.ChargingPlan
import com.pekwaab.app.data.model.Place
import com.pekwaab.app.data.model.PlaceKind
import com.pekwaab.app.data.model.TrafficIncident
import com.pekwaab.app.data.model.TrafficKind
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.data.model.TripPoint
import com.pekwaab.app.data.model.displayName
import com.pekwaab.app.data.repo.RoutePlanSnapshot
import com.pekwaab.app.data.repo.TrafficSnapshot
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatAge
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.formatDuration
import com.pekwaab.app.ui.formatEta
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.util.RouteGeometry
import kotlin.math.cos

/**
 * Route planner: destination search or manual coordinates, route/energy/charging summary and nearby
 * traffic. The last plan is served from Room, with a Cached badge, when the API is unreachable.
 *
 * There is no map SDK: the polyline is drawn as a schematic in a Compose `Canvas`.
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

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("Route", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Search a destination or type coordinates, then plan an energy-aware route.",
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
                Text(if (plan.planning) "Planning…" else "Plan route")
            }
            OutlinedButton(
                onClick = viewModel::clearRoute,
                enabled = plan.plan != null || state.query.isNotBlank() || state.manualLat.isNotBlank(),
            ) {
                Text("Clear route")
            }
        }

        if (plan.planning) {
            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
        }

        state.message?.let { message ->
            Text(message, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
        }
        plan.error?.let { error ->
            Text(error, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
        }

        if (plan.fromCache) {
            CachedBadge("Cached route", plan.cachedAtMs)
        }

        RouteSummaryCard(plan = plan)

        val estimateError = plan.estimateError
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
            chargingError = plan.chargingError,
        )

        TrafficCard(
            snapshot = traffic,
            refreshing = state.trafficRefreshing,
            error = state.trafficError,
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
            Text("Origin", style = MaterialTheme.typography.titleMedium)
            val lat = state.originLat
            val lon = state.originLon
            if (lat != null && lon != null) {
                Text(
                    "${formatNumber(lat, 5)}, ${formatNumber(lon, 5)}",
                    style = MaterialTheme.typography.bodyMedium,
                )
            } else {
                Text("Locating…", style = MaterialTheme.typography.bodyMedium)
            }
            Text(
                if (state.originFromGps) {
                    "Current GPS fix"
                } else {
                    "No GPS fix: using the default origin (São Paulo, Praça da Sé)"
                },
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            TextButton(onClick = onUseCurrentPosition, enabled = !state.locating) {
                Text(if (state.locating) "Locating…" else "Use current position")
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
            Text("Destination", style = MaterialTheme.typography.titleMedium)
            state.selectedPlace?.let { place ->
                Text(
                    "Selected: ${place.name}",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
            OutlinedTextField(
                value = state.query,
                onValueChange = onQueryChange,
                label = { Text("Search places") },
                placeholder = { Text("e.g. posto, charging, café") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            if (state.searching) {
                LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
            }
            state.searchError?.let {
                Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
            }
            state.results.forEach { place ->
                PlaceRow(place = place, onClick = { onPickPlace(place) })
            }
            TextButton(onClick = { onManualModeChange(!state.manualMode) }) {
                Text(if (state.manualMode) "Search by name" else "Enter coordinates manually")
            }
            if (state.manualMode) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = state.manualLat,
                        onValueChange = onManualLatChange,
                        label = { Text("Latitude") },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                        modifier = Modifier.weight(1f),
                    )
                    OutlinedTextField(
                        value = state.manualLon,
                        onValueChange = onManualLonChange,
                        label = { Text("Longitude") },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                        modifier = Modifier.weight(1f),
                    )
                }
                Text(
                    "Latitude -90..90, longitude -180..180.",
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
        Icon(placeIcon(place.kind), contentDescription = place.kind.displayName())
        Column(modifier = Modifier.weight(1f)) {
            Text(place.name, style = MaterialTheme.typography.titleSmall)
            Text(
                place.kind.displayName() + (place.address?.let { " • $it" } ?: ""),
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
            Text("Planned route", style = MaterialTheme.typography.titleMedium)
            plan.plan?.destinationLabel?.takeIf { it.isNotBlank() }?.let { label ->
                Text("To $label", style = MaterialTheme.typography.bodyMedium)
            }
            Text(
                "${formatDistance(route.distanceM)}  •  ${formatDuration(route.durationS)}  •  " +
                    "avg ${formatNumber(RouteGeometry.averageSpeedKmh(route.distanceM, route.durationS))} km/h",
                style = MaterialTheme.typography.titleLarge,
                fontWeight = FontWeight.Bold,
            )
            Text(
                "ETA ${formatEta(System.currentTimeMillis(), route.durationS)} if you leave now",
                style = MaterialTheme.typography.bodyMedium,
            )
            RouteSchematic(geometry = route.geometry)
            Text(
                "${route.geometry.size} geometry points",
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
private fun EnergyCard(estimate: TripEstimate?) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text("Energy", style = MaterialTheme.typography.titleMedium)
            if (estimate == null) {
                Text(
                    "No estimate yet. Plan a route to see energy, fuel and state of charge.",
                    style = MaterialTheme.typography.bodyMedium,
                )
                return@Column
            }
            Text("${formatNumber(estimate.energyWh)} Wh", style = MaterialTheme.typography.titleLarge)
            estimate.fuelLiters?.let {
                Text("Fuel ${formatNumber(it, 2)} L", style = MaterialTheme.typography.bodyMedium)
            }
            estimate.socAfterPercent?.let {
                Text("SoC after: ${formatNumber(it, 0)}%", style = MaterialTheme.typography.bodyMedium)
            }
            Text(
                "Altitude gain ${formatNumber(estimate.altitudeGainM)} m",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            HorizontalDivider(modifier = Modifier.padding(vertical = 4.dp))
            Text(
                "Rolling ${formatNumber(estimate.breakdown.rollingWh)} Wh  •  " +
                    "aero ${formatNumber(estimate.breakdown.aeroWh)} Wh  •  " +
                    "grade ${formatNumber(estimate.breakdown.gradeWh)} Wh  •  " +
                    "aux ${formatNumber(estimate.breakdown.auxWh)} Wh",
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
            Text("Charging", style = MaterialTheme.typography.titleMedium)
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
                    "No charging stops needed."
                } else {
                    "${plan.stops.size} stop(s) • ${formatNumber(plan.totalChargeMinutes, 0)} min charging"
                },
                style = MaterialTheme.typography.titleSmall,
            )
            if (!plan.feasible) {
                Text(
                    "No feasible charging plan with the current stations; charge before departure.",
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
                        "${formatDistance(stop.atDistanceM)} • ${formatNumber(stop.chargeMinutes, 0)} min • " +
                            "${formatNumber(stop.arrivalSocPercent, 0)}% → " +
                            "${formatNumber(stop.departureSocPercent, 0)}%",
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        "${formatNumber(stop.station.powerKw, 0)} kW" +
                            (stop.station.available?.let { available ->
                                " • $available/${stop.station.total ?: available} available"
                            } ?: ""),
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
                Text("Traffic", style = MaterialTheme.typography.titleMedium)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (refreshing) {
                        Text("Loading…", style = MaterialTheme.typography.bodySmall)
                    }
                    TextButton(onClick = onRefresh, enabled = !refreshing) {
                        Icon(Icons.Filled.Refresh, contentDescription = "Refresh traffic")
                        Text("Refresh")
                    }
                }
            }
            if (snapshot.fromCache) {
                CachedBadge("Cached traffic", snapshot.cachedAtMs)
            }
            error?.let {
                Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
            }
            if (snapshot.incidents.isEmpty()) {
                Text(
                    "No incidents nearby.",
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
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Icon(
            trafficIcon(incident.kind),
            contentDescription = incident.kind.displayName(),
            tint = if (incident.severity >= 3) {
                MaterialTheme.colorScheme.error
            } else {
                MaterialTheme.colorScheme.onSurfaceVariant
            },
        )
        Column(modifier = Modifier.weight(1f)) {
            Text(
                "${incident.kind.displayName()} • severity ${incident.severity}/3",
                style = MaterialTheme.typography.titleSmall,
            )
            Text(
                buildString {
                    append("Reported ${formatAge(incident.reportedAtMs)} ago")
                    incident.delayS?.let { append(" • delay ${formatNumber(it / 60.0, 0)} min") }
                    if (incident.source.isNotBlank()) append(" • ${incident.source}")
                },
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
            "$label" + (cachedAtMs?.let { " • ${formatClock(it)}" } ?: ""),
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
