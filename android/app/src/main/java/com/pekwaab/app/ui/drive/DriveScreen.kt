package com.pekwaab.app.ui.drive

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.data.model.HazardAlert
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.i18n.asString
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.formatDuration
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.ui.labelRes
import com.pekwaab.app.util.hasLocationPermission

/**
 * Tracking screen: start/stop toggle, live speed/altitude/distance and the energy estimate
 * returned by `POST /v1/trips/estimate` for the last points.
 *
 * While tracking it also shows the dismissible proximity banner for the nearest hazard from
 * `GET /v1/alerts`; [HazardAlertAnnouncer] speaks each new hazard once. The banner stays even when
 * announcements are muted.
 */
@Composable
fun DriveScreen() {
    val container = LocalPekwaab.current
    val viewModel: DriveViewModel = viewModel(
        factory = remember(container) { DriveViewModel.factory(container) },
    )
    val state by viewModel.state.collectAsStateWithLifecycle()
    val hazards by viewModel.hazardsSnapshot.collectAsStateWithLifecycle()
    val obd2 by viewModel.obd2State.collectAsStateWithLifecycle()
    val alert by viewModel.alert.collectAsStateWithLifecycle()
    val alertsMuted by viewModel.alertsMuted.collectAsStateWithLifecycle()
    val obdSpeed = obd2.telemetry.speedKmh?.takeIf { obd2.connected }
    val context = LocalContext.current
    var permissionMessage by remember { mutableStateOf<Int?>(null) }

    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { result ->
        if (result.values.any { it }) {
            permissionMessage = null
            viewModel.start()
        } else {
            permissionMessage = R.string.drive_permission_required
        }
    }

    fun toggleTracking(checked: Boolean) {
        if (!checked) {
            viewModel.stop()
            return
        }
        if (context.hasLocationPermission()) {
            permissionMessage = null
            viewModel.start()
        } else {
            permissionLauncher.launch(
                arrayOf(
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION,
                ),
            )
        }
    }

    val stateError = state.error?.asString()
    val errorText = stateError ?: permissionMessage?.let { stringResource(it) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.app_name), style = MaterialTheme.typography.headlineMedium)
        Text(
            stringResource(R.string.drive_subtitle),
            style = MaterialTheme.typography.bodyMedium,
        )

        alert?.let { hazardAlert ->
            HazardBanner(alert = hazardAlert, onDismiss = viewModel::dismissAlert)
        }

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Switch(checked = state.tracking, onCheckedChange = ::toggleTracking)
                    Spacer(modifier = Modifier.width(12.dp))
                    Text(
                        stringResource(
                            if (state.tracking) R.string.drive_tracking_on else R.string.drive_tracking_off,
                        ),
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
                Text(
                    stringResource(
                        R.string.unit_speed_kmh,
                        formatNumber(obdSpeed ?: state.speedKmh),
                    ),
                    style = MaterialTheme.typography.displaySmall,
                    fontWeight = FontWeight.Bold,
                )
                Text(
                    stringResource(
                        if (obdSpeed != null) R.string.drive_speed_obd2 else R.string.drive_speed_gps,
                    ),
                    style = MaterialTheme.typography.bodySmall,
                )
                Text(
                    stringResource(
                        R.string.drive_altitude,
                        state.altitudeM?.let {
                            stringResource(R.string.unit_distance_m, formatNumber(it, 0))
                        } ?: "—",
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    stringResource(R.string.drive_distance, formatDistance(state.distanceM)),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    pluralStringResource(R.plurals.points_recorded, state.pointCount, state.pointCount),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    stringResource(
                        if (hazards.fromCache) R.string.drive_hazards_cached else R.string.drive_hazards,
                        hazards.hazards.size,
                    ),
                    style = MaterialTheme.typography.bodySmall,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Switch(checked = alertsMuted, onCheckedChange = viewModel::setAlertsMuted)
                    Spacer(modifier = Modifier.width(12.dp))
                    Text(
                        stringResource(R.string.drive_hazard_alerts_mute),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
                state.latitude?.let { lat ->
                    Text(
                        stringResource(
                            R.string.drive_position,
                            formatNumber(lat, 5),
                            formatNumber(state.longitude ?: 0.0, 5),
                        ),
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }

        EstimateCard(state.estimate, state.estimateFromCache, state.estimateCachedAtMs)

        errorText?.let { message ->
            Text(
                message,
                color = MaterialTheme.colorScheme.error,
                style = MaterialTheme.typography.bodyMedium,
            )
        }

        Spacer(modifier = Modifier.height(4.dp))
    }
}

/** Dismissible proximity banner: hazard icon, localized kind and the distance/ETA tuple. */
@Composable
private fun HazardBanner(alert: HazardAlert, onDismiss: () -> Unit) {
    val etaSeconds = alert.etaS
    val detail = if (etaSeconds != null) {
        stringResource(
            R.string.drive_hazard_alert_detail,
            formatDistance(alert.distanceM),
            formatNumber(etaSeconds, 0),
        )
    } else {
        stringResource(R.string.drive_hazard_alert_detail_no_eta, formatDistance(alert.distanceM))
    }
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.errorContainer,
            contentColor = MaterialTheme.colorScheme.onErrorContainer,
        ),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Icon(Icons.Filled.Warning, contentDescription = null)
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    stringResource(alert.kind.labelRes()),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(detail, style = MaterialTheme.typography.bodyMedium)
            }
            IconButton(onClick = onDismiss) {
                Icon(
                    Icons.Filled.Close,
                    contentDescription = stringResource(R.string.action_dismiss),
                )
            }
        }
    }
}

@Composable
private fun EstimateCard(estimate: TripEstimate?, fromCache: Boolean, cachedAtMs: Long?) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(stringResource(R.string.drive_estimate_title), style = MaterialTheme.typography.titleMedium)
            if (fromCache) {
                Text(
                    if (cachedAtMs != null) {
                        stringResource(R.string.drive_estimate_cached_at, formatClock(cachedAtMs))
                    } else {
                        stringResource(R.string.drive_estimate_cached)
                    },
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.secondary,
                )
            }
            if (estimate == null) {
                Text(
                    stringResource(R.string.drive_estimate_waiting),
                    style = MaterialTheme.typography.bodyMedium,
                )
                return@Column
            }
            Text(
                stringResource(
                    R.string.drive_estimate_energy,
                    stringResource(R.string.unit_energy_wh, formatNumber(estimate.energyWh)),
                    formatDistance(estimate.distanceM),
                ),
                style = MaterialTheme.typography.titleLarge,
            )
            Text(
                stringResource(
                    R.string.drive_estimate_duration,
                    formatDuration(estimate.durationS),
                    stringResource(R.string.unit_speed_kmh, formatNumber(estimate.averageSpeedKmh)),
                    stringResource(R.string.unit_distance_m, formatNumber(estimate.altitudeGainM)),
                ),
                style = MaterialTheme.typography.bodyMedium,
            )
            estimate.fuelLiters?.let { liters ->
                Text(
                    stringResource(
                        R.string.drive_estimate_fuel,
                        stringResource(R.string.unit_liters, formatNumber(liters, 2)),
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            HorizontalDivider(modifier = Modifier.padding(vertical = 6.dp))
            BreakdownRow(R.string.drive_breakdown_rolling, estimate.breakdown.rollingWh)
            BreakdownRow(R.string.drive_breakdown_aero, estimate.breakdown.aeroWh)
            BreakdownRow(R.string.drive_breakdown_grade, estimate.breakdown.gradeWh)
            BreakdownRow(R.string.drive_breakdown_aux, estimate.breakdown.auxWh)
        }
    }
}

@Composable
private fun BreakdownRow(@StringRes labelRes: Int, value: Double) {
    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        Text(stringResource(labelRes), style = MaterialTheme.typography.bodyMedium)
        Text(
            stringResource(R.string.unit_energy_wh, formatNumber(value)),
            style = MaterialTheme.typography.bodyMedium,
        )
    }
}
