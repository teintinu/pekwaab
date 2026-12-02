package com.pekwaab.app.ui.voice

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.R
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.ui.labelRes
import com.pekwaab.app.voice.VoiceCommand
import com.pekwaab.app.voice.VoiceCommandParser
import com.pekwaab.app.voice.VoiceReplies
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * Turns a transcript into an action and a spoken reply.
 *
 * The parsing itself lives in [VoiceCommandParser], which is deliberately free of Android APIs.
 */
class ConversarViewModel(
    private val parser: VoiceCommandParser,
    private val tracking: TrackingRepository,
    private val hazards: HazardsRepository,
) : ViewModel() {

    data class UiState(
        val transcript: String = "",
        val reply: UiText? = null,
        val replyId: Long = 0L,
        val error: UiText? = null,
    )

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    fun handleUtterance(text: String) {
        if (text.isBlank()) return
        _state.update { it.copy(transcript = text, error = null) }
        viewModelScope.launch {
            val reply = when (val command = parser.parse(text)) {
                is VoiceCommand.ReportHazard -> reportHazard(command)
                VoiceCommand.StartTracking ->
                    if (tracking.start()) VoiceReplies.trackingStarted() else VoiceReplies.trackingNeedsPermission()

                VoiceCommand.StopTracking -> {
                    tracking.stop()
                    VoiceReplies.trackingStopped()
                }

                VoiceCommand.ReadStatus -> VoiceReplies.status(tracking.state.value)
                is VoiceCommand.Unknown -> VoiceReplies.notUnderstood(text)
            }
            _state.update { it.copy(reply = reply, replyId = it.replyId + 1) }
        }
    }

    fun reportError(message: UiText) {
        _state.update { it.copy(error = message) }
    }

    private suspend fun reportHazard(command: VoiceCommand.ReportHazard): UiText {
        val position = tracking.currentLatLon() ?: return VoiceReplies.locationUnavailable()
        return try {
            val outcome = hazards.report(command.kind, position.first, position.second)
            val name = UiText.Res(command.kind.labelRes())
            if (outcome.uploaded) {
                VoiceReplies.hazardReported(name)
            } else {
                VoiceReplies.hazardQueued(name)
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            VoiceReplies.hazardFailed(
                e.message?.let(UiText::Raw) ?: UiText.Res(R.string.error_unknown),
            )
        }
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                ConversarViewModel(
                    parser = container.voiceCommandParser,
                    tracking = container.trackingRepository,
                    hazards = container.hazardsRepository,
                )
            }
        }
    }
}
