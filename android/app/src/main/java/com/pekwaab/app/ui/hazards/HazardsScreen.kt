package com.pekwaab.app.ui.hazards

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.data.model.Hazard
import com.pekwaab.app.data.model.HazardKind
import com.pekwaab.app.i18n.asString
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatDistance
import com.pekwaab.app.ui.formatNumber
import com.pekwaab.app.ui.labelRes
import com.pekwaab.app.util.Geo

/**
 * Nearby hazards (`GET /v1/hazards?bbox=...`), offline reporting and confirm/deny votes.
 *
 * Cached results are labelled with their timestamp; reports made without connectivity are queued
 * locally and uploaded by `HazardSyncWorker`.
 */
@Composable
fun HazardsScreen() {
    val container = LocalPekwaab.current
    val viewModel: HazardsViewModel = viewModel(
        factory = remember(container) { HazardsViewModel.factory(container) },
    )
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snapshot by viewModel.snapshot.collectAsStateWithLifecycle()
    val pendingFlow = remember(container) { container.hazardsRepository.pendingCountFlow() }
    val pending by pendingFlow.collectAsStateWithLifecycle(initialValue = 0)

    LaunchedEffect(Unit) {
        viewModel.refresh()
    }

    Column(
        modifier = Modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.hazards_title), style = MaterialTheme.typography.headlineMedium)
        Text(
            stringResource(R.string.hazards_subtitle),
            style = MaterialTheme.typography.bodyMedium,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(onClick = viewModel::refresh, enabled = !state.loading) {
                Text(
                    stringResource(
                        if (state.loading) R.string.state_searching else R.string.hazards_refresh,
                    ),
                )
            }
            if (state.loading) {
                CircularProgressIndicator()
            }
        }

        if (snapshot.fromCache && snapshot.cachedAtMs != null) {
            Text(
                stringResource(R.string.hazards_cached, formatClock(snapshot.cachedAtMs!!)),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.secondary,
            )
        }
        if (pending > 0) {
            Text(
                pluralStringResource(R.plurals.pending_reports, pending, pending),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.secondary,
            )
        }

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(
                    stringResource(R.string.hazards_report_title),
                    style = MaterialTheme.typography.titleSmall,
                )
                Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    HazardKind.entries.forEach { kind ->
                        val label = stringResource(kind.labelRes())
                        if (kind == state.selectedKind) {
                            Button(onClick = { viewModel.selectKind(kind) }) {
                                Text(label)
                            }
                        } else {
                            OutlinedButton(onClick = { viewModel.selectKind(kind) }) {
                                Text(label)
                            }
                        }
                    }
                }
                Button(
                    onClick = viewModel::report,
                    enabled = !state.reporting,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        if (state.reporting) {
                            stringResource(R.string.hazards_reporting)
                        } else {
                            stringResource(
                                R.string.hazards_report_action,
                                stringResource(state.selectedKind.labelRes()),
                            )
                        },
                    )
                }
            }
        }

        state.message?.asString()?.let {
            Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.primary)
        }
        state.error?.asString()?.let {
            Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
        }

        LazyColumn(
            modifier = Modifier.fillMaxWidth().weight(1f),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(snapshot.hazards, key = { it.id }) { hazard ->
                HazardCard(
                    hazard = hazard,
                    distanceMeters = distanceTo(hazard, state.originLat, state.originLon),
                    onConfirm = { viewModel.vote(hazard.id, true) },
                    onDeny = { viewModel.vote(hazard.id, false) },
                )
            }
        }
    }
}

private fun distanceTo(hazard: Hazard, lat: Double?, lon: Double?): Double? =
    if (lat == null || lon == null) {
        null
    } else {
        Geo.haversineMeters(lat, lon, hazard.lat, hazard.lon)
    }

@Composable
private fun HazardCard(
    hazard: Hazard,
    distanceMeters: Double?,
    onConfirm: () -> Unit,
    onDeny: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(
                stringResource(hazard.kind.labelRes()),
                style = MaterialTheme.typography.titleMedium,
            )
            distanceMeters?.let {
                Text(formatDistance(it), style = MaterialTheme.typography.bodyMedium)
            }
            Text(
                stringResource(
                    R.string.hazards_confidence,
                    stringResource(R.string.unit_percent, formatNumber(hazard.confidence * 100.0, 0)),
                ) + "  •  " + stringResource(
                    R.string.hazards_votes,
                    hazard.confirmations,
                    hazard.denials,
                ),
                style = MaterialTheme.typography.bodySmall,
            )
            if (hazard.id.startsWith("pending-")) {
                Text(
                    stringResource(R.string.hazards_saved_locally),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.secondary,
                )
            } else {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = onConfirm) { Text(stringResource(R.string.hazards_confirm)) }
                    OutlinedButton(onClick = onDeny) { Text(stringResource(R.string.hazards_deny)) }
                }
            }
        }
    }
}
