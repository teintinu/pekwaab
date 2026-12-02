package com.pekwaab.app.ui.vehicle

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
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.data.model.VehicleKind
import com.pekwaab.app.data.model.displayName
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.ui.formatClock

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
        Text("Veículo", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Perfil usado pelo backend para estimar energia e combustível.",
            style = MaterialTheme.typography.bodyMedium,
        )

        if (state.fromCache) {
            Text(
                "Perfil em cache" + (state.cachedAtMs?.let { " de ${formatClock(it)}" } ?: ""),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.secondary,
            )
        }

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Tipo de veículo", style = MaterialTheme.typography.titleSmall)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    VehicleKind.entries.forEach { kind ->
                        if (kind == state.kind) {
                            Button(onClick = { viewModel.setKind(kind) }) {
                                Text(kind.displayName())
                            }
                        } else {
                            OutlinedButton(onClick = { viewModel.setKind(kind) }) {
                                Text(kind.displayName())
                            }
                        }
                    }
                }

                if (state.loading) {
                    CircularProgressIndicator()
                }

                ProfileField(
                    label = "Bateria utilizável (kWh)",
                    value = state.batteryKwh,
                    onValueChange = viewModel::setBatteryKwh,
                )
                ProfileField(
                    label = "Consumo de referência (Wh/km)",
                    value = state.consumptionWhPerKm,
                    onValueChange = viewModel::setConsumptionWhPerKm,
                )
                ProfileField(
                    label = "Bateria atual (%)",
                    value = state.batterySocPercent,
                    onValueChange = viewModel::setBatterySocPercent,
                )
                ProfileField(
                    label = "Combustível (L/100 km)",
                    value = state.fuelLPer100Km,
                    onValueChange = viewModel::setFuelLPer100Km,
                )
                ProfileField(
                    label = "Tanque (L)",
                    value = state.tankLiters,
                    onValueChange = viewModel::setTankLiters,
                )
                ProfileField(
                    label = "Massa (kg)",
                    value = state.massKg,
                    onValueChange = viewModel::setMassKg,
                )
                ProfileField(
                    label = "Área de arrasto (m²)",
                    value = state.dragArea,
                    onValueChange = viewModel::setDragArea,
                )

                Button(
                    onClick = viewModel::save,
                    enabled = !state.saving,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(if (state.saving) "Salvando…" else "Salvar perfil")
                }
                state.message?.let {
                    Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.primary)
                }
                state.error?.let {
                    Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error)
                }
            }
        }
    }
}

@Composable
private fun ProfileField(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
        modifier = Modifier.fillMaxWidth(),
    )
}
