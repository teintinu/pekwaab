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

    /**
     * Tunable vocabulary; the defaults cover the eight app languages. Phrases are matched on a
     * lowercased, accent-free form, so "Schlaglöcher" and "schlaglocher" are equivalent.
     */
    data class Keywords(
        val pothole: List<String> = listOf(
            "buraco", "burado", "cratera", "buraqueira", "pothole",
            "bache", "baches", "hoyo",
            "nid de poule", "trou",
            "schlagloch", "schlaglocher", "loch",
            "kuil", "put", "gat",
            "яма", "ямы", "выбоина", "выбоины",
            "坑洞", "坑", "路面坑洞",
        ),
        val accident: List<String> = listOf(
            "acidente", "batida", "colisao", "abalroamento", "accident",
            "accidente", "choque", "colision",
            "accident", "collision", "accrochage",
            "unfall", "kollision", "crash",
            "ongeval", "aanrijding", "botsing",
            "авария", "дтп", "столкновение",
            "事故", "车祸", "碰撞",
        ),
        val flooding: List<String> = listOf(
            "alagamento", "alagado", "alagada", "alagados", "alagadas",
            "enchente", "inundacao", "inundada", "inundado", "flooding",
            "inundacion", "inundado", "inundada", "riada",
            "inondation", "inonde", "inondee", "crue",
            "uberschwemmung", "hochwasser",
            "overstroming", "ondergelopen", "wateroverlast",
            "затопление", "наводнение", "потоп",
            "积水", "洪水", "水淹", "内涝",
        ),
        val start: List<String> = listOf(
            "iniciar", "inicia", "comecar", "comeca", "ligar rastreamento",
            "iniciar viagem", "gravar", "start tracking", "start",
            "iniciar", "empieza", "empezar", "comenzar", "iniciar viaje", "grabar",
            "demarrer", "demarre", "commencer", "commence", "enregistrer",
            "starten", "starte", "beginnen", "aufzeichnen", "losfahren",
            "starten", "begin", "beginnen", "opnemen",
            "начать", "начинай", "старт", "запустить", "поехали",
            "开始", "启动", "开始记录",
        ),
        val stop: List<String> = listOf(
            "parar", "pare", "encerrar", "encerra", "finalizar", "finaliza",
            "desligar", "stop tracking", "stop",
            "detener", "deten", "parar", "termine", "terminar", "finalizar",
            "arreter", "arrete", "terminer", "finir",
            "stoppen", "stoppe", "anhalten", "beenden",
            "stoppen", "beeindigen", "beeindige",
            "остановить", "останови", "стоп", "завершить", "закончить",
            "停止", "结束",
        ),
        val status: List<String> = listOf(
            "status", "situacao", "leitura", "como estou", "resumo",
            "relatorio", "estado atual",
            "estado", "situacion", "resumen", "como estoy", "informe",
            "etat", "statut", "resume", "rapport",
            "zustand", "stand", "zusammenfassung", "bericht",
            "toestand", "overzicht", "samenvatting",
            "статус", "состояние", "положение", "сводка", "отчет",
            "状态", "情况", "报告",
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
        // Chinese has no word separators, so an anchored match would miss phrases inside a sentence.
        if (CJK.containsMatchIn(normalizedPhrase)) return text.contains(normalizedPhrase)
        val pattern = patterns.getOrPut(normalizedPhrase) {
            Regex("(?<![\\p{L}\\p{N}])" + Regex.escape(normalizedPhrase) + "(?![\\p{L}\\p{N}])")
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
        val NON_ALPHANUMERIC = Regex("[^\\p{L}\\p{N}]+")
        val CJK = Regex("[\\u3400-\\u4DBF\\u4E00-\\u9FFF\\uF900-\\uFAFF]")
    }
}
