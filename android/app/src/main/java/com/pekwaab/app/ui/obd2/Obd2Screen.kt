package com.pekwaab.app.ui.obd2

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.data.obd2.BleObd2Transport
import com.pekwaab.app.data.obd2.LinkState
import com.pekwaab.app.data.obd2.Obd2State
import com.pekwaab.app.data.obd2.TelemetrySyncStatus
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatEnglishNumber
import com.pekwaab.app.util.hasObd2Permissions
import com.pekwaab.app.util.obd2RuntimePermissions

/**
 * OBD-II screen: Bluetooth permission, adapter scan/connect, live telemetry and stored DTCs.
 *
 * The copy is English because the feature is new (the older screens still carry inline pt-BR
 * strings, which are scheduled to move to resources together before 1.0).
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
    var permissionError by remember { mutableStateOf<String?>(null) }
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
            permissionError = "Bluetooth permission is required to find and talk to the adapter"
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
        Text("OBD-II", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Live speed, RPM, fuel, coolant and battery voltage from a Bluetooth LE ELM327 adapter.",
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

        (state.error ?: permissionError)?.let { message ->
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
                "No ELM327/OBD adapters found. Check that the adapter is powered and in range.",
                style = MaterialTheme.typography.bodySmall,
            )
        }

        if (devices.isNotEmpty() && !state.connected) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(
                    modifier = Modifier.padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text("Adapters found", style = MaterialTheme.typography.titleMedium)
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
            "EV battery state of charge is not a standard OBD-II PID, so the adapter cannot read it. " +
                "Pekwaab uploads the profile's last state of charge with the live speed, RPM and " +
                "voltage. It only reads data and never clears trouble codes.",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.secondary,
        )
    }
}

@Composable
private fun PermissionCard(onGrant: () -> Unit) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("Bluetooth permission", style = MaterialTheme.typography.titleMedium)
            Text(
                "Pekwaab needs nearby-device access on Android 12+ (location on older versions) to " +
                    "find and talk to the OBD-II adapter. The data stays between the phone and the adapter.",
                style = MaterialTheme.typography.bodyMedium,
            )
            Button(onClick = onGrant) { Text("Grant permission") }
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
                    Text(linkLabel(state.link), style = MaterialTheme.typography.titleMedium)
                    if (state.connected || state.connecting) {
                        state.adapterName?.let {
                            Text("Adapter: $it", style = MaterialTheme.typography.bodyMedium)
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
                        "Last adapter: ${state.savedName ?: address}",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (state.connected) {
                    Button(onClick = onDisconnect) { Text("Disconnect") }
                } else {
                    Button(onClick = onScan, enabled = !state.scanning && !state.connecting) {
                        Text(if (state.scanning) "Scanning…" else "Scan for adapters")
                    }
                    if (state.savedAddress != null) {
                        OutlinedButton(
                            onClick = onReconnect,
                            enabled = !state.scanning && !state.connecting,
                        ) {
                            Text(if (state.connecting) "Connecting…" else "Reconnect")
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
            Text(target.name ?: "Unnamed adapter", style = MaterialTheme.typography.bodyLarge)
            Text(target.address, style = MaterialTheme.typography.bodySmall)
        }
        Text("Connect", style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
private fun TelemetryCard(state: Obd2State, syncStatus: TelemetrySyncStatus) {
    val telemetry = state.telemetry
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("Live data", style = MaterialTheme.typography.titleMedium)
            Text(
                "${telemetry.speedKmh?.let { formatEnglishNumber(it, 0) } ?: "—"} km/h",
                style = MaterialTheme.typography.displaySmall,
                fontWeight = FontWeight.Bold,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Metric(
                    label = "RPM",
                    value = telemetry.rpm?.let { formatEnglishNumber(it, 0) } ?: "—",
                    modifier = Modifier.weight(1f),
                )
                Metric(
                    label = "Fuel",
                    value = telemetry.fuelPercent?.let { "${formatEnglishNumber(it)} %" } ?: "—",
                    modifier = Modifier.weight(1f),
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Metric(
                    label = "Coolant",
                    value = telemetry.coolantC?.let { "${formatEnglishNumber(it, 0)} °C" } ?: "—",
                    modifier = Modifier.weight(1f),
                )
                Metric(
                    label = "Battery",
                    value = telemetry.voltage?.let { "${formatEnglishNumber(it)} V" } ?: "—",
                    modifier = Modifier.weight(1f),
                )
            }
            state.updatedAtMs?.let {
                Text(
                    "Updated ${formatClock(it)}" +
                        if (state.connected) "" else " (last reading)",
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
            Text("Trouble codes", style = MaterialTheme.typography.titleMedium)
            if (dtcs.isEmpty()) {
                Text("No trouble codes reported.", style = MaterialTheme.typography.bodyMedium)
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
            TextButton(onClick = onDismiss) { Text("Dismiss") }
        }
    }
}

private fun linkLabel(link: LinkState): String = when (link) {
    LinkState.Idle -> "Not connected"
    LinkState.Scanning -> "Scanning…"
    is LinkState.Connecting -> "Connecting…"
    is LinkState.Connected -> "Connected"
    LinkState.Disconnected -> "Disconnected"
    is LinkState.Error -> "Connection error"
}

/** Small profile-sync caption: a clock stamp or the backend's "no profile" answer. */
private fun telemetrySyncLabel(status: TelemetrySyncStatus): String = when (status) {
    TelemetrySyncStatus.Idle -> "SoC not synced yet"
    TelemetrySyncStatus.NotConfigured -> "not configured"
    is TelemetrySyncStatus.Synced -> "SoC synced ${formatClock(status.atMs)}"
}
