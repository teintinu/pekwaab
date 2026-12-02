package com.pekwaab.app.ui.drive

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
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
import androidx.compose.material3.Card
import androidx.compose.material3.HorizontalDivider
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.data.model.TripEstimate
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.formatDuration
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.util.hasLocationPermission

/**
 * Tracking screen: start/stop toggle, live speed/altitude/distance and the energy estimate
 * returned by `POST /v1/trips/estimate` for the last points.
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
    val obdSpeed = obd2.telemetry.speedKmh?.takeIf { obd2.connected }
    val context = LocalContext.current
    var permissionMessage by remember { mutableStateOf<String?>(null) }

    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { result ->
        if (result.values.any { it }) {
            permissionMessage = null
            viewModel.start()
        } else {
            permissionMessage = "Permissão de localização necessária para monitorar a viagem"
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

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("Pekwaab", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Monitoramento da viagem, altitude e estimativa de energia",
            style = MaterialTheme.typography.bodyMedium,
        )

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Switch(checked = state.tracking, onCheckedChange = ::toggleTracking)
                    Spacer(modifier = Modifier.width(12.dp))
                    Text(
                        if (state.tracking) "Monitorando" else "Parado",
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
                Text(
                    "${formatNumber(obdSpeed ?: state.speedKmh)} km/h",
                    style = MaterialTheme.typography.displaySmall,
                    fontWeight = FontWeight.Bold,
                )
                Text(
                    if (obdSpeed != null) "Velocidade do OBD-II" else "Velocidade do GPS",
                    style = MaterialTheme.typography.bodySmall,
                )
                Text(
                    "Altitude ${state.altitudeM?.let { "${formatNumber(it)} m" } ?: "—"}  •  " +
                        "Distância ${formatDistance(state.distanceM)}  •  ${state.pointCount} pontos",
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    "Riscos próximos ${hazards.hazards.size}" +
                        if (hazards.fromCache) " (cache)" else "",
                    style = MaterialTheme.typography.bodySmall,
                )
                state.latitude?.let { lat ->
                    Text(
                        "Posição ${formatNumber(lat, 5)}, ${formatNumber(state.longitude ?: 0.0, 5)}",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }

        EstimateCard(state.estimate, state.estimateFromCache, state.estimateCachedAtMs)

        (state.error ?: permissionMessage)?.let { message ->
            Text(
                message,
                color = MaterialTheme.colorScheme.error,
                style = MaterialTheme.typography.bodyMedium,
            )
        }

        Spacer(modifier = Modifier.height(4.dp))
    }
}

@Composable
private fun EstimateCard(estimate: TripEstimate?, fromCache: Boolean, cachedAtMs: Long?) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text("Estimativa de energia", style = MaterialTheme.typography.titleMedium)
            if (fromCache) {
                Text(
                    "Sem conexão: último cálculo em cache" +
                        (cachedAtMs?.let { " de ${formatClock(it)}" } ?: ""),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.secondary,
                )
            }
            if (estimate == null) {
                Text(
                    "Aguardando pelo menos 2 pontos do GPS para estimar.",
                    style = MaterialTheme.typography.bodyMedium,
                )
                return@Column
            }
            Text(
                "${formatNumber(estimate.energyWh)} Wh  •  ${formatDistance(estimate.distanceM)}",
                style = MaterialTheme.typography.titleLarge,
            )
            Text(
                "Duração ${formatDuration(estimate.durationS)}  •  média " +
                    "${formatNumber(estimate.averageSpeedKmh)} km/h  •  ganho de altitude " +
                    "${formatNumber(estimate.altitudeGainM)} m",
                style = MaterialTheme.typography.bodyMedium,
            )
            estimate.fuelLiters?.let { liters ->
                Text("Combustível ${formatNumber(liters, 2)} L", style = MaterialTheme.typography.bodyMedium)
            }
            HorizontalDivider(modifier = Modifier.padding(vertical = 6.dp))
            BreakdownRow("Rolamento", estimate.breakdown.rollingWh)
            BreakdownRow("Aerodinâmica", estimate.breakdown.aeroWh)
            BreakdownRow("Aclive", estimate.breakdown.gradeWh)
            BreakdownRow("Auxiliares", estimate.breakdown.auxWh)
        }
    }
}

@Composable
private fun BreakdownRow(label: String, value: Double) {
    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        Text(label, style = MaterialTheme.typography.bodyMedium)
        Text("${formatNumber(value)} Wh", style = MaterialTheme.typography.bodyMedium)
    }
}
