package com.pekwaab.app.voice

import com.pekwaab.app.data.model.HazardKind

/**
 * A command understood by the "Conversar" screen.
 *
 * The parser that produces these is plain Kotlin, so it is unit tested without a device or the
 * `SpeechRecognizer` API.
 */
sealed interface VoiceCommand {
    data class ReportHazard(val kind: HazardKind) : VoiceCommand
    data object StartTracking : VoiceCommand
    data object StopTracking : VoiceCommand
    data object ReadStatus : VoiceCommand
    data class Unknown(val text: String) : VoiceCommand
}
