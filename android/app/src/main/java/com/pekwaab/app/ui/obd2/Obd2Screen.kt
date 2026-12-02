package com.pekwaab.app.ui.obd2

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.data.obd2.BleObd2Transport
import com.pekwaab.app.data.obd2.LinkState
import com.pekwaab.app.data.obd2.Obd2State
import com.pekwaab.app.data.obd2.TelemetrySyncStatus
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.util.hasObd2Permissions
import com.pekwaab.app.util.obd2RuntimePermissions

/**
 * OBD-II screen: Bluetooth permission, adapter scan/connect, live telemetry and stored DTCs.
 */
@Composable
fun Obd2Screen() {
    val container = LocalPekwaab.current
    val viewModel: Obd2ViewModel = viewModel(
        factory = remember(container) { Obd2ViewModel.factory(container) },
    )
    val state by viewModel.state.collectAsStateWithLifecycle()
    val syncStatus by viewModel.syncStatus.collectAsStateWithLifecycle()
    val devices by viewModel.devices.collectAsStateWithLifecycle()
    val scanned by viewModel.scanned.collectAsStateWithLifecycle()
    val context = LocalContext.current
    var permissionError by remember { mutableStateOf<Int?>(null) }
    var permissionsGranted by remember { mutableStateOf(context.hasObd2Permissions()) }
    var pendingAction by remember { mutableStateOf<(() -> Unit)?>(null) }

    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) {
        permissionsGranted = context.hasObd2Permissions()
        if (permissionsGranted) {
            permissionError = null
            pendingAction?.invoke()
        } else {
            permissionError = R.string.obd2_permission_error
        }
        pendingAction = null
    }

    fun withPermissions(action: () -> Unit) {
        if (context.hasObd2Permissions()) {
            permissionsGranted = true
            permissionError = null
            action()
        } else {
            pendingAction = action
            permissionLauncher.launch(obd2RuntimePermissions())
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.obd2_title), style = MaterialTheme.typography.headlineMedium)
        Text(
            stringResource(R.string.obd2_subtitle),
            style = MaterialTheme.typography.bodyMedium,
        )

        if (!permissionsGranted) {
            PermissionCard(
                onGrant = { permissionLauncher.launch(obd2RuntimePermissions()) },
            )
        }

        ConnectionCard(
            state = state,
            onScan = { withPermissions { viewModel.scan() } },
            onReconnect = { withPermissions { viewModel.reconnect() } },
            onDisconnect = viewModel::disconnect,
        )

        val permissionText = permissionError?.let { stringResource(it) }
        (state.error ?: permissionText)?.let { message ->
            ErrorCard(
                message = message,
                onDismiss = {
                    viewModel.clearError()
                    permissionError = null
                },
            )
        }

        if (!state.connected &&
            !state.scanning &&
            scanned &&
            devices.isEmpty() &&
            state.error == null &&
            permissionError == null
        ) {
            Text(
                stringResource(R.string.obd2_no_adapters),
                style = MaterialTheme.typography.bodySmall,
            )
        }

        if (devices.isNotEmpty() && !state.connected) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(
                    modifier = Modifier.padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(
                        stringResource(R.string.obd2_adapters_found),
                        style = MaterialTheme.typography.titleMedium,
                    )
                    devices.forEach { target ->
                        AdapterRow(target, onClick = {
                            withPermissions { viewModel.connect(target) }
                        })
                    }
                }
            }
        }

        TelemetryCard(state, syncStatus)

        DtcCard(state.dtcs)

        Text(
            stringResource(R.string.obd2_note),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.secondary,
        )
    }
}

@Composable
private fun PermissionCard(onGrant: () -> Unit) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                stringResource(R.string.obd2_permission_title),
                style = MaterialTheme.typography.titleMedium,
            )
            Text(
                stringResource(R.string.obd2_permission_rationale),
                style = MaterialTheme.typography.bodyMedium,
            )
            Button(onClick = onGrant) { Text(stringResource(R.string.obd2_grant)) }
        }
    }
}

@Composable
private fun ConnectionCard(
    state: Obd2State,
    onScan: () -> Unit,
    onReconnect: () -> Unit,
    onDisconnect: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        stringResource(linkLabelRes(state.link)),
                        style = MaterialTheme.typography.titleMedium,
                    )
                    if (state.connected || state.connecting) {
                        state.adapterName?.let {
                            Text(
                                stringResource(R.string.obd2_adapter, it),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                        state.adapterAddress?.let {
                            Text(it, style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
                if (state.scanning || state.connecting) {
                    CircularProgressIndicator()
                }
            }
            if (!state.connected) {
                state.savedAddress?.let { address ->
                    Text(
                        stringResource(R.string.obd2_last_adapter, state.savedName ?: address),
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (state.connected) {
                    Button(onClick = onDisconnect) { Text(stringResource(R.string.obd2_disconnect)) }
                } else {
                    Button(onClick = onScan, enabled = !state.scanning && !state.connecting) {
                        Text(
                            stringResource(
                                if (state.scanning) R.string.obd2_scanning else R.string.obd2_scan,
                            ),
                        )
                    }
                    if (state.savedAddress != null) {
                        OutlinedButton(
                            onClick = onReconnect,
                            enabled = !state.scanning && !state.connecting,
                        ) {
                            Text(
                                stringResource(
                                    if (state.connecting) R.string.obd2_connecting else R.string.obd2_reconnect,
                                ),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun AdapterRow(target: BleObd2Transport.Target, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(
                target.name ?: stringResource(R.string.obd2_unnamed_adapter),
                style = MaterialTheme.typography.bodyLarge,
            )
            Text(target.address, style = MaterialTheme.typography.bodySmall)
        }
        Text(stringResource(R.string.obd2_connect), style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
private fun TelemetryCard(state: Obd2State, syncStatus: TelemetrySyncStatus) {
    val telemetry = state.telemetry
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(R.string.obd2_live_data), style = MaterialTheme.typography.titleMedium)
            Text(
                stringResource(
                    R.string.unit_speed_kmh,
                    telemetry.speedKmh?.let { formatNumber(it, 0) } ?: "—",
                ),
                style = MaterialTheme.typography.displaySmall,
                fontWeight = FontWeight.Bold,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Metric(
                    label = stringResource(R.string.obd2_metric_rpm),
                    value = telemetry.rpm?.let { formatNumber(it, 0) } ?: "—",
                    modifier = Modifier.weight(1f),
                )
                Metric(
                    label = stringResource(R.string.obd2_metric_fuel),
                    value = telemetry.fuelPercent
                        ?.let { stringResource(R.string.unit_percent, formatNumber(it)) }
                        ?: "—",
                    modifier = Modifier.weight(1f),
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Metric(
                    label = stringResource(R.string.obd2_metric_coolant),
                    value = telemetry.coolantC
                        ?.let { stringResource(R.string.unit_celsius, formatNumber(it, 0)) }
                        ?: "—",
                    modifier = Modifier.weight(1f),
                )
                Metric(
                    label = stringResource(R.string.obd2_metric_battery),
                    value = telemetry.voltage
                        ?.let { stringResource(R.string.unit_volts, formatNumber(it)) }
                        ?: "—",
                    modifier = Modifier.weight(1f),
                )
            }
            state.updatedAtMs?.let {
                Text(
                    stringResource(
                        if (state.connected) R.string.obd2_updated else R.string.obd2_updated_last,
                        formatClock(it),
                    ),
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            Text(
                telemetrySyncLabel(syncStatus),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.secondary,
            )
        }
    }
}

@Composable
private fun Metric(label: String, value: String, modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Text(label, style = MaterialTheme.typography.labelMedium)
        Text(value, style = MaterialTheme.typography.titleLarge)
    }
}

@Composable
private fun DtcCard(dtcs: List<String>) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                stringResource(R.string.obd2_trouble_codes),
                style = MaterialTheme.typography.titleMedium,
            )
            if (dtcs.isEmpty()) {
                Text(
                    stringResource(R.string.obd2_no_trouble_codes),
                    style = MaterialTheme.typography.bodyMedium,
                )
            } else {
                dtcs.forEach { code ->
                    Text(code, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Medium)
                }
            }
        }
    }
}

@Composable
private fun ErrorCard(message: String, onDismiss: () -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.errorContainer,
        ),
    ) {
        Row(
            modifier = Modifier.padding(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                message,
                modifier = Modifier.weight(1f),
                color = MaterialTheme.colorScheme.onErrorContainer,
                style = MaterialTheme.typography.bodyMedium,
            )
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_dismiss)) }
        }
    }
}

@StringRes
private fun linkLabelRes(link: LinkState): Int = when (link) {
    LinkState.Idle -> R.string.obd2_not_connected
    LinkState.Scanning -> R.string.obd2_scanning
    is LinkState.Connecting -> R.string.obd2_connecting
    is LinkState.Connected -> R.string.obd2_connected
    LinkState.Disconnected -> R.string.obd2_disconnected
    is LinkState.Error -> R.string.obd2_connection_error
}

/** Small profile-sync caption: a clock stamp or the backend's "no profile" answer. */
@Composable
private fun telemetrySyncLabel(status: TelemetrySyncStatus): String = when (status) {
    TelemetrySyncStatus.Idle -> stringResource(R.string.obd2_soc_not_synced)
    TelemetrySyncStatus.NotConfigured -> stringResource(R.string.obd2_soc_not_configured)
    is TelemetrySyncStatus.Synced -> stringResource(R.string.obd2_soc_synced, formatClock(status.atMs))
}
