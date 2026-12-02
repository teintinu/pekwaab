package com.pekwaab.app.guidance

import android.content.Context
import android.speech.tts.TextToSpeech
import java.util.Locale

/**
 * Speaks turn-by-turn instructions with [TextToSpeech].
 *
 * This is a separate engine from the one used by the push-to-talk "Talk" screen, so the manual voice
 * commands keep working while guidance is running and neither screen can shut the other one up. The
 * engine follows the app locale (the same rule as the recognizer in `VoiceAssistant`).
 *
 * Guidance must never take the app down when TTS is missing (no engine installed, a device without
 * speech data, a broken vendor engine): every failure is caught, [onUnavailable] is reported to the
 * UI, and the rest of the route screen keeps working. All methods must be called from the main
 * thread; [destroy] releases the engine.
 */
class GuidanceSpeaker(private val context: Context) {

    /** Called once when the platform has no usable speech engine. */
    var onUnavailable: () -> Unit = {}

    private var tts: TextToSpeech? = null
    private var ready = false
    private var unavailable = false

    /**
     * Text spoken before the engine finished initializing; the first instruction is often produced
     * in the same second as the engine creation, so it is queued instead of dropped.
     */
    private var pending: String? = null

    /** Whether a speech engine was created and initialized. */
    val isReady: Boolean
        get() = ready

    /** Whether the platform reported that it cannot speak at all. */
    val isUnavailable: Boolean
        get() = unavailable

    /** Creates the engine. Safe to call more than once; a failure is reported via [onUnavailable]. */
    fun start() {
        if (tts != null || unavailable) return
        ready = false
        val engine = try {
            TextToSpeech(context.applicationContext) { status -> onInit(status) }
        } catch (e: Exception) {
            null
        }
        if (engine == null) {
            markUnavailable()
        } else {
            tts = engine
        }
    }

    /**
     * Speaks [text], interrupting any instruction still being spoken. Returns `false` when nothing
     * could be spoken (no engine, blank text, engine error); it never throws.
     */
    fun speak(text: String): Boolean {
        if (text.isBlank()) return false
        if (unavailable) return false
        if (!ready) {
            pending = text
            return true
        }
        return try {
            tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, UTTERANCE_ID) == TextToSpeech.SUCCESS
        } catch (e: Exception) {
            false
        }
    }

    /** Stops the current utterance and drops anything queued before the engine is ready. */
    fun stop() {
        pending = null
        try {
            tts?.stop()
        } catch (e: Exception) {
            // A vendor engine that throws on stop() must not break the screen.
            markUnavailable()
        }
    }

    /** Stops speaking and releases the engine. */
    fun destroy() {
        pending = null
        ready = false
        try {
            tts?.stop()
        } catch (e: Exception) {
            // Ignored: the engine is being torn down anyway.
        }
        try {
            tts?.shutdown()
        } catch (e: Exception) {
            // Ignored: shutdown failures from vendor engines are not actionable.
        }
        tts = null
    }

    private fun onInit(status: Int) {
        if (status != TextToSpeech.SUCCESS) {
            markUnavailable()
            return
        }
        ready = true
        // Follow the in-app language when the platform has a voice for it; otherwise keep the
        // device default rather than failing the whole guidance.
        try {
            val locale = appLocale()
            val availability = tts?.isLanguageAvailable(locale)
            // LANG_AVAILABLE (0) and above; LANG_MISSING_DATA/LANG_NOT_SUPPORTED are negative.
            if (availability != null && availability >= TextToSpeech.LANG_AVAILABLE) {
                tts?.language = locale
            }
        } catch (e: Exception) {
            // A missing voice is not fatal: speak with the engine's default voice.
        }
        val queued = pending
        pending = null
        if (queued != null) speak(queued)
    }

    private fun markUnavailable() {
        if (unavailable) return
        unavailable = true
        ready = false
        pending = null
        onUnavailable()
    }

    /** The app locale (set by the in-app picker), which the spoken instructions follow. */
    private fun appLocale(): Locale = context.resources.configuration.locales[0]

    private companion object {
        const val UTTERANCE_ID = "pekwaab-guidance"
    }
}
