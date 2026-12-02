package com.pekwaab.app.ui.vehicle

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.R
import com.pekwaab.app.data.model.VehicleKind
import com.pekwaab.app.data.model.VehicleProfile
import com.pekwaab.app.data.obd2.TelemetrySync
import com.pekwaab.app.data.repo.VehicleRepository
import com.pekwaab.app.data.repo.VehicleSnapshot
import com.pekwaab.app.i18n.UiText
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** Editable vehicle profile with an offline cache indicator. */
class VehicleViewModel(
    private val repository: VehicleRepository,
    private val telemetrySync: TelemetrySync,
) : ViewModel() {

    data class UiState(
        val loading: Boolean = true,
        val saving: Boolean = false,
        val kind: VehicleKind = VehicleKind.ELECTRIC,
        val batteryKwh: String = "",
        val consumptionWhPerKm: String = "",
        val fuelLPer100Km: String = "",
        val tankLiters: String = "",
        val massKg: String = "",
        val dragArea: String = "",
        val batterySocPercent: String = "",
        val fromCache: Boolean = false,
        val cachedAtMs: Long? = null,
        val message: UiText? = null,
        val error: UiText? = null,
    )

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    init {
        load()
    }

    fun load() {
        viewModelScope.launch {
            _state.update { it.copy(loading = true, message = null, error = null) }
            try {
                val snapshot = repository.load()
                _state.update { current -> current.applySnapshot(snapshot) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                val cached = runCatching { repository.cached() }.getOrNull()
                if (cached?.profile != null) {
                    _state.update { current ->
                        current.applySnapshot(cached).copy(
                            error = UiText.Res(R.string.vehicle_offline_cache),
                        )
                    }
                } else {
                    _state.update {
                        it.copy(
                            loading = false,
                            error = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.vehicle_error_load),
                        )
                    }
                }
            }
        }
    }

    fun setKind(kind: VehicleKind) = _state.update { it.copy(kind = kind) }

    fun setBatteryKwh(value: String) = _state.update { it.copy(batteryKwh = value) }

    fun setConsumptionWhPerKm(value: String) = _state.update { it.copy(consumptionWhPerKm = value) }

    fun setFuelLPer100Km(value: String) = _state.update { it.copy(fuelLPer100Km = value) }

    fun setTankLiters(value: String) = _state.update { it.copy(tankLiters = value) }

    fun setMassKg(value: String) = _state.update { it.copy(massKg = value) }

    fun setDragArea(value: String) = _state.update { it.copy(dragArea = value) }

    fun setBatterySocPercent(value: String) = _state.update { it.copy(batterySocPercent = value) }

    fun save() {
        if (_state.value.saving) return
        viewModelScope.launch {
            val current = _state.value
            val profile = VehicleProfile(
                kind = current.kind,
                batteryKwhUsable = current.batteryKwh.toDoubleOrNull(),
                referenceConsumptionWhPerKm = current.consumptionWhPerKm.toDoubleOrNull(),
                fuelLPer100Km = current.fuelLPer100Km.toDoubleOrNull(),
                tankLiters = current.tankLiters.toDoubleOrNull(),
                massKg = current.massKg.toDoubleOrNull(),
                dragArea = current.dragArea.toDoubleOrNull(),
                batterySocPercent = current.batterySocPercent.toDoubleOrNull(),
            )
            _state.update { it.copy(saving = true, message = null, error = null) }
            try {
                val saved = repository.save(profile)
                // A saved profile clears the OBD-II sync's 404 latch and updates its state of
                // charge, so the next reading can be applied without restarting the app.
                telemetrySync.onProfileSaved(saved)
                _state.update {
                    it.applyProfile(saved).copy(
                        saving = false,
                        message = UiText.Res(R.string.vehicle_saved),
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update {
                    it.copy(
                        saving = false,
                        error = UiText.Res(
                            R.string.vehicle_error_save,
                            listOf(
                                e.message?.let(UiText::Raw)
                                    ?: UiText.Res(R.string.error_no_connection),
                            ),
                        ),
                    )
                }
            }
        }
    }

    private fun UiState.applySnapshot(snapshot: VehicleSnapshot): UiState =
        applyProfile(snapshot.profile).copy(
            loading = false,
            fromCache = snapshot.fromCache,
            cachedAtMs = snapshot.cachedAtMs,
            message = if (snapshot.fromCache) {
                UiText.Res(R.string.vehicle_loaded_cache)
            } else {
                message
            },
        )

    private fun UiState.applyProfile(profile: VehicleProfile?): UiState {
        if (profile == null) {
            return copy(loading = false)
        }
        return copy(
            loading = false,
            kind = profile.kind,
            batteryKwh = profile.batteryKwhUsable.orEmpty(),
            consumptionWhPerKm = profile.referenceConsumptionWhPerKm.orEmpty(),
            fuelLPer100Km = profile.fuelLPer100Km.orEmpty(),
            tankLiters = profile.tankLiters.orEmpty(),
            massKg = profile.massKg.orEmpty(),
            dragArea = profile.dragArea.orEmpty(),
            batterySocPercent = profile.batterySocPercent.orEmpty(),
        )
    }

    private fun Double?.orEmpty(): String = this?.let { trimNumber(it) } ?: ""

    private fun trimNumber(value: Double): String =
        if (value % 1.0 == 0.0) value.toLong().toString() else value.toString()

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                VehicleViewModel(container.vehicleRepository, container.telemetrySync)
            }
        }
    }
}
