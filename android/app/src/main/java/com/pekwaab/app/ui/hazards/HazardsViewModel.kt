package com.pekwaab.app.ui.hazards

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.R
import com.pekwaab.app.data.model.HazardKind
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.HazardsSnapshot
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.i18n.UiText
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** Nearby hazards, offline report queue and votes. */
class HazardsViewModel(
    private val repository: HazardsRepository,
    private val tracking: TrackingRepository,
) : ViewModel() {

    data class UiState(
        val loading: Boolean = false,
        val reporting: Boolean = false,
        val selectedKind: HazardKind = HazardKind.POTHOLE,
        val originLat: Double? = null,
        val originLon: Double? = null,
        val message: UiText? = null,
        val error: UiText? = null,
    )

    val snapshot: StateFlow<HazardsSnapshot> = repository.snapshot

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    init {
        viewModelScope.launch { repository.loadCached() }
    }

    fun refresh() {
        if (_state.value.loading) return
        viewModelScope.launch {
            _state.update { it.copy(loading = true, error = null, message = null) }
            val position = tracking.currentLatLon()
            if (position == null) {
                val cached = repository.loadCached()
                _state.update {
                    it.copy(
                        loading = false,
                        error = null,
                        message = if (cached.hazards.isEmpty()) {
                            UiText.Res(R.string.hazards_error_location)
                        } else {
                            UiText.Res(R.string.hazards_error_no_location_cache)
                        },
                    )
                }
                return@launch
            }
            try {
                repository.refresh(position.first, position.second)
                _state.update {
                    it.copy(loading = false, originLat = position.first, originLon = position.second)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update {
                    it.copy(
                        loading = false,
                        error = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.hazards_error_load),
                    )
                }
            }
        }
    }

    fun selectKind(kind: HazardKind) = _state.update { it.copy(selectedKind = kind) }

    fun report() {
        if (_state.value.reporting) return
        viewModelScope.launch {
            _state.update { it.copy(reporting = true, message = null, error = null) }
            val position = tracking.currentLatLon()
            if (position == null) {
                _state.update {
                    it.copy(reporting = false, error = UiText.Res(R.string.hazards_error_report_location))
                }
                return@launch
            }
            try {
                val outcome = repository.report(
                    kind = _state.value.selectedKind,
                    lat = position.first,
                    lon = position.second,
                )
                _state.update {
                    it.copy(
                        reporting = false,
                        message = if (outcome.uploaded) {
                            UiText.Res(R.string.hazards_reported_uploaded)
                        } else {
                            UiText.Res(R.string.hazards_reported_queued)
                        },
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update {
                    it.copy(
                        reporting = false,
                        error = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.hazards_error_report),
                    )
                }
            }
        }
    }

    fun vote(hazardId: String, confirm: Boolean) {
        viewModelScope.launch {
            val hazard = repository.snapshot.value.hazards.firstOrNull { it.id == hazardId } ?: return@launch
            try {
                repository.vote(hazard, confirm)
                _state.update {
                    it.copy(
                        message = UiText.Res(
                            if (confirm) R.string.hazards_vote_confirmed else R.string.hazards_vote_denied,
                        ),
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update {
                    it.copy(
                        error = UiText.Res(
                            R.string.hazards_error_vote,
                            listOf(e.message?.let(UiText::Raw) ?: UiText.Res(R.string.error_unknown)),
                        ),
                    )
                }
            }
        }
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                HazardsViewModel(container.hazardsRepository, container.trackingRepository)
            }
        }
    }
}
