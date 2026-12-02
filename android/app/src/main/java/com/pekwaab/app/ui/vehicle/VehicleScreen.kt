package com.pekwaab.app.ui.vehicle

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.data.model.VehicleKind
import com.pekwaab.app.i18n.asString
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.labelRes

/** Vehicle profile editor (`GET`/`PUT /v1/vehicle`). */
@Composable
fun VehicleScreen() {
    val container = LocalPekwaab.current
    val viewModel: VehicleViewModel = viewModel(
        factory = remember(container) { VehicleViewModel.factory(container) },
    )
    val state by viewModel.state.collectAsStateWithLifecycle()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.vehicle_title), style = MaterialTheme.typography.headlineMedium)
        Text(
            stringResource(R.string.vehicle_subtitle),
            style = MaterialTheme.typography.bodyMedium,
        )

        if (state.fromCache) {
            Text(
                state.cachedAtMs?.let {
                    stringResource(R.string.vehicle_cached_at, formatClock(it))
                } ?: stringResource(R.string.vehicle_cached),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.secondary,
            )
        }

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(stringResource(R.string.vehicle_kind), style = MaterialTheme.typography.titleSmall)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    VehicleKind.entries.forEach { kind ->
                        val label = stringResource(kind.labelRes())
                        if (kind == state.kind) {
                            Button(onClick = { viewModel.setKind(kind) }) {
                                Text(label)
                            }
                        } else {
                            OutlinedButton(onClick = { viewModel.setKind(kind) }) {
                                Text(label)
                            }
                        }
                    }
                }

                if (state.loading) {
                    CircularProgressIndicator()
                }

                ProfileField(
                    labelRes = R.string.vehicle_battery_usable,
                    value = state.batteryKwh,
                    onValueChange = viewModel::setBatteryKwh,
                )
                ProfileField(
                    labelRes = R.string.vehicle_consumption,
                    value = state.consumptionWhPerKm,
                    onValueChange = viewModel::setConsumptionWhPerKm,
                )
                ProfileField(
                    labelRes = R.string.vehicle_soc,
                    value = state.batterySocPercent,
                    onValueChange = viewModel::setBatterySocPercent,
                )
                ProfileField(
                    labelRes = R.string.vehicle_fuel,
                    value = state.fuelLPer100Km,
                    onValueChange = viewModel::setFuelLPer100Km,
                )
                ProfileField(
                    labelRes = R.string.vehicle_tank,
                    value = state.tankLiters,
                    onValueChange = viewModel::setTankLiters,
                )
                ProfileField(
                    labelRes = R.string.vehicle_mass,
                    value = state.massKg,
                    onValueChange = viewModel::setMassKg,
                )
                ProfileField(
                    labelRes = R.string.vehicle_drag_area,
                    value = state.dragArea,
                    onValueChange = viewModel::setDragArea,
                )

                Button(
                    onClick = viewModel::save,
                    enabled = !state.saving,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        stringResource(
                            if (state.saving) R.string.vehicle_saving else R.string.vehicle_save,
                        ),
                    )
                }
                state.message?.asString()?.let {
                    Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.primary)
                }
                state.error?.asString()?.let {
                    Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
                }
            }
        }
    }
}

@Composable
private fun ProfileField(
    @StringRes labelRes: Int,
    value: String,
    onValueChange: (String) -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(stringResource(labelRes)) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
        modifier = Modifier.fillMaxWidth(),
    )
}
