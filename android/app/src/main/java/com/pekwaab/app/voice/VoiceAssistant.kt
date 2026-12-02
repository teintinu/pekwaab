package com.pekwaab.app.voice

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.speech.tts.TextToSpeech
import java.util.Locale

/**
 * Small wrapper around [SpeechRecognizer] and [TextToSpeech].
 *
 * It only produces text and speaks text; interpreting the transcript is [VoiceCommandParser]'s job.
 * All methods must be called from the main thread.
 */
class VoiceAssistant(private val context: Context) {

    var onTranscript: (String) -> Unit = {}
    var onListeningChanged: (Boolean) -> Unit = {}
    var onSpeechError: (String) -> Unit = {}

    private var recognizer: SpeechRecognizer? = null
    private var tts: TextToSpeech? = null
    private var ttsReady = false

    init {
        tts = TextToSpeech(context.applicationContext) { status ->
            ttsReady = status == TextToSpeech.SUCCESS
            if (ttsReady) {
                tts?.language = preferredLocale()
            }
        }
    }

    fun isRecognitionAvailable(): Boolean = SpeechRecognizer.isRecognitionAvailable(context)

    fun startListening() {
        if (!isRecognitionAvailable()) {
            onSpeechError("Reconhecimento de voz indisponível neste aparelho")
            return
        }
        if (recognizer == null) {
            recognizer = SpeechRecognizer.createSpeechRecognizer(context).also {
                it.setRecognitionListener(listener)
            }
        }
        onListeningChanged(true)
        recognizer?.startListening(recognitionIntent())
    }

    fun stopListening() {
        recognizer?.stopListening()
    }

    fun speak(text: String) {
        if (!ttsReady) {
            onSpeechError("Síntese de voz indisponível")
            return
        }
        tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, UTTERANCE_ID)
    }

    fun destroy() {
        recognizer?.destroy()
        recognizer = null
        tts?.stop()
        tts?.shutdown()
        tts = null
        ttsReady = false
    }

    private fun recognitionIntent(): Intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
        putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
        putExtra(RecognizerIntent.EXTRA_LANGUAGE, LANGUAGE_TAG)
        putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
        putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, false)
    }

    private fun preferredLocale(): Locale =
        Locale.getAvailableLocales().firstOrNull { it.toLanguageTag() == LANGUAGE_TAG } ?: Locale.getDefault()

    private val listener = object : RecognitionListener {
        override fun onReadyForSpeech(params: Bundle?) = Unit
        override fun onBeginningOfSpeech() = Unit
        override fun onRmsChanged(rmsdB: Float) = Unit
        override fun onBufferReceived(buffer: ByteArray?) = Unit
        override fun onEndOfSpeech() {
            onListeningChanged(false)
        }

        override fun onError(error: Int) {
            onListeningChanged(false)
            onSpeechError(errorMessage(error))
        }

        override fun onResults(results: Bundle?) {
            onListeningChanged(false)
            val text = results
                ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                ?.firstOrNull()
                .orEmpty()
            if (text.isBlank()) {
                onSpeechError("Não ouvi nada")
            } else {
                onTranscript(text)
            }
        }

        override fun onPartialResults(partialResults: Bundle?) = Unit
        override fun onEvent(eventType: Int, params: Bundle?) = Unit
    }

    private fun errorMessage(error: Int): String = when (error) {
        SpeechRecognizer.ERROR_AUDIO -> "Erro de áudio"
        SpeechRecognizer.ERROR_CLIENT -> "Erro do cliente de voz"
        SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> "Permissão de microfone necessária"
        SpeechRecognizer.ERROR_NETWORK -> "Sem rede para reconhecimento de voz"
        SpeechRecognizer.ERROR_NETWORK_TIMEOUT -> "Tempo esgotado no reconhecimento de voz"
        SpeechRecognizer.ERROR_NO_MATCH -> "Não entendi o que foi dito"
        SpeechRecognizer.ERROR_RECOGNIZER_BUSY -> "Reconhecedor ocupado, tente novamente"
        SpeechRecognizer.ERROR_SERVER -> "Erro no servidor de reconhecimento"
        SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> "Nenhuma fala detectada"
        else -> "Falha no reconhecimento de voz"
    }

    private companion object {
        const val LANGUAGE_TAG = "pt-BR"
        const val UTTERANCE_ID = "pekwaab-voice"
    }
}
