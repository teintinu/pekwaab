package com.pekwaab.app.voice

import com.pekwaab.app.data.model.HazardKind
import java.text.Normalizer
import java.util.Locale

/**
 * Maps a spoken (transcribed) sentence to a [VoiceCommand].
 *
 * The parser is deliberately independent from Android: no `SpeechRecognizer`, no `Context`, no
 * coroutines. `SpeechRecognizer` produces text, this class decides what it means, the caller
 * performs the action and speaks the reply.
 *
 * Matching is phrase based on an accent-insensitive, punctuation-free version of the input, with
 * word boundaries so that e.g. "parabéns" is not read as "para" (stop).
 */
class VoiceCommandParser(
    private val keywords: Keywords = Keywords(),
) {

    /** Tunable vocabulary; the defaults cover pt-BR with a few English fallbacks. */
    data class Keywords(
        val pothole: List<String> = listOf("buraco", "burado", "cratera", "buraqueira", "pothole"),
        val accident: List<String> = listOf("acidente", "batida", "colisao", "abalroamento", "accident"),
        val flooding: List<String> = listOf(
            "alagamento",
            "alagado",
            "alagada",
            "alagados",
            "alagadas",
            "enchente",
            "inundacao",
            "inundada",
            "inundado",
            "flooding",
        ),
        val start: List<String> = listOf(
            "iniciar",
            "inicia",
            "comecar",
            "comeca",
            "ligar rastreamento",
            "iniciar viagem",
            "gravar",
            "start tracking",
            "start",
        ),
        val stop: List<String> = listOf(
            "parar",
            "pare",
            "encerrar",
            "encerra",
            "finalizar",
            "finaliza",
            "desligar",
            "stop tracking",
            "stop",
        ),
        val status: List<String> = listOf(
            "status",
            "situacao",
            "leitura",
            "como estou",
            "resumo",
            "relatorio",
            "estado atual",
        ),
    )

    /** Parses [input]; never throws, unknown speech becomes [VoiceCommand.Unknown]. */
    fun parse(input: String): VoiceCommand {
        val text = normalize(input)
        if (text.isEmpty()) return VoiceCommand.Unknown(input)

        hazardKind(text)?.let { return VoiceCommand.ReportHazard(it) }

        if (keywords.stop.any { containsPhrase(text, it) }) return VoiceCommand.StopTracking
        if (keywords.start.any { containsPhrase(text, it) }) return VoiceCommand.StartTracking
        if (keywords.status.any { containsPhrase(text, it) }) return VoiceCommand.ReadStatus

        return VoiceCommand.Unknown(input)
    }

    private fun hazardKind(text: String): HazardKind? = when {
        keywords.pothole.any { containsPhrase(text, it) } -> HazardKind.POTHOLE
        keywords.accident.any { containsPhrase(text, it) } -> HazardKind.ACCIDENT
        keywords.flooding.any { containsPhrase(text, it) } -> HazardKind.FLOODING
        else -> null
    }

    private fun containsPhrase(text: String, phrase: String): Boolean {
        val normalizedPhrase = normalize(phrase)
        if (normalizedPhrase.isEmpty()) return false
        val pattern = patterns.getOrPut(normalizedPhrase) {
            Regex("(?<![a-z0-9])" + Regex.escape(normalizedPhrase) + "(?![a-z0-9])")
        }
        return pattern.containsMatchIn(text)
    }

    private fun normalize(raw: String): String {
        val withoutAccents = Normalizer.normalize(raw, Normalizer.Form.NFD)
            .replace(MARKERS, "")
        return withoutAccents.lowercase(Locale.ROOT)
            .replace(NON_ALPHANUMERIC, " ")
            .trim()
    }

    private val patterns = HashMap<String, Regex>()

    private companion object {
        val MARKERS = Regex("\\p{Mn}+")
        val NON_ALPHANUMERIC = Regex("[^a-z0-9]+")
    }
}
