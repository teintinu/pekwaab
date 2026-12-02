package com.pekwaab.app.ui.obd2

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.data.obd2.BleObd2Transport
import com.pekwaab.app.data.obd2.Obd2Repository
import com.pekwaab.app.data.obd2.Obd2State
import com.pekwaab.app.data.obd2.TelemetrySync
import com.pekwaab.app.data.obd2.TelemetrySyncStatus
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

/** Adapter scan results and actions for the OBD-II screen. */
class Obd2ViewModel(
    private val repository: Obd2Repository,
    telemetrySync: TelemetrySync,
) : ViewModel() {

    val state: StateFlow<Obd2State> = repository.state

    /** Whether the last reading reached the backend, and why it did not. */
    val syncStatus: StateFlow<TelemetrySyncStatus> = telemetrySync.status

    private val _devices = MutableStateFlow<List<BleObd2Transport.Target>>(emptyList())
    val devices: StateFlow<List<BleObd2Transport.Target>> = _devices.asStateFlow()

    private val _scanned = MutableStateFlow(false)
    val scanned: StateFlow<Boolean> = _scanned.asStateFlow()

    fun scan() {
        viewModelScope.launch(Dispatchers.IO) {
            _devices.value = repository.scan()
            _scanned.value = true
        }
    }

    fun connect(target: BleObd2Transport.Target) {
        viewModelScope.launch(Dispatchers.IO) { repository.connect(target) }
    }

    fun reconnect() {
        viewModelScope.launch(Dispatchers.IO) { repository.reconnect() }
    }

    fun disconnect() {
        viewModelScope.launch(Dispatchers.IO) { repository.disconnect() }
    }

    fun clearError() = repository.clearError()

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer { Obd2ViewModel(container.obd2Repository, container.telemetrySync) }
        }
    }
}
