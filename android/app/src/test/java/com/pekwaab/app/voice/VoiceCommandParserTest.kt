package com.pekwaab.app.voice

import com.pekwaab.app.data.model.HazardKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Unit tests for the voice command parser. Plain JVM tests: the parser has no Android dependency.
 */
class VoiceCommandParserTest {

    private val parser = VoiceCommandParser()

    @Test
    fun `pothole phrases report a pothole`() {
        listOf(
            "buraco",
            "tem um buraco na via",
            "cuidado, buraco!",
            "burado aqui",
            "cratera na pista",
        ).forEach { phrase ->
            assertEquals(phrase, VoiceCommand.ReportHazard(HazardKind.POTHOLE), parser.parse(phrase))
        }
    }

    @Test
    fun `accident phrases report an accident`() {
        listOf(
            "acidente",
            "tem um acidente na frente",
            "deu uma batida aqui",
            "colisão na curva",
        ).forEach { phrase ->
            assertEquals(phrase, VoiceCommand.ReportHazard(HazardKind.ACCIDENT), parser.parse(phrase))
        }
    }

    @Test
    fun `flooding phrases report flooding`() {
        listOf(
            "alagamento",
            "rua alagada",
            "enchente aqui",
            "inundação na via",
        ).forEach { phrase ->
            assertEquals(phrase, VoiceCommand.ReportHazard(HazardKind.FLOODING), parser.parse(phrase))
        }
    }

    @Test
    fun `start phrases start tracking`() {
        listOf(
            "iniciar",
            "iniciar monitoramento",
            "começar a gravar",
            "comecar",
            "start",
            "start tracking",
        ).forEach { phrase ->
            assertEquals(phrase, VoiceCommand.StartTracking, parser.parse(phrase))
        }
    }

    @Test
    fun `stop phrases stop tracking`() {
        listOf(
            "parar",
            "pare",
            "parar de gravar",
            "encerrar",
            "encerrar viagem",
            "finalizar",
            "stop",
        ).forEach { phrase ->
            assertEquals(phrase, VoiceCommand.StopTracking, parser.parse(phrase))
        }
    }

    @Test
    fun `status phrases read the status`() {
        listOf(
            "status",
            "como estou",
            "qual a situação",
            "leitura",
            "resumo da viagem",
        ).forEach { phrase ->
            assertEquals(phrase, VoiceCommand.ReadStatus, parser.parse(phrase))
        }
    }

    @Test
    fun `unknown speech is reported as unknown`() {
        listOf(
            "bom dia",
            "toca uma música",
            "toca uma música",
            "qual o preço da gasolina",
        ).forEach { phrase ->
            val command = parser.parse(phrase)
            assertTrue("Expected unknown for '$phrase', got $command", command is VoiceCommand.Unknown)
            assertEquals(phrase, (command as VoiceCommand.Unknown).text)
        }
    }

    @Test
    fun `case and accents are normalized`() {
        assertEquals(
            VoiceCommand.ReportHazard(HazardKind.FLOODING),
            parser.parse("ALAGAMENTO"),
        )
        assertEquals(
            VoiceCommand.ReportHazard(HazardKind.ACCIDENT),
            parser.parse("Colisão"),
        )
        assertEquals(VoiceCommand.StartTracking, parser.parse("Iniciar"))
    }

    @Test
    fun `word boundaries avoid false positives`() {
        // "parabéns" must not be read as the stop keyword "para".
        assertTrue(parser.parse("parabéns pelo trabalho") is VoiceCommand.Unknown)
        // "buraqueira" is still a pothole, but an unrelated word containing "buraco" is not.
        assertTrue(parser.parse("buraco") is VoiceCommand.ReportHazard)
        assertTrue(parser.parse("virou uma bagunça") is VoiceCommand.Unknown)
    }

    @Test
    fun `empty input is unknown`() {
        assertTrue(parser.parse("") is VoiceCommand.Unknown)
        assertTrue(parser.parse("   ") is VoiceCommand.Unknown)
    }

    @Test
    fun `hazard takes precedence over tracking verbs`() {
        assertEquals(
            VoiceCommand.ReportHazard(HazardKind.POTHOLE),
            parser.parse("buraco, parabéns"),
        )
    }

    @Test
    fun `custom keywords are honoured`() {
        val custom = VoiceCommandParser(
            VoiceCommandParser.Keywords(
                pothole = listOf("cratera"),
                accident = emptyList(),
                flooding = emptyList(),
                start = listOf("vai"),
                stop = listOf("chega"),
                status = listOf("situação"),
            ),
        )
        assertEquals(VoiceCommand.ReportHazard(HazardKind.POTHOLE), custom.parse("cratera"))
        assertEquals(VoiceCommand.StartTracking, custom.parse("vai"))
        assertEquals(VoiceCommand.StopTracking, custom.parse("chega"))
        assertTrue(custom.parse("buraco") is VoiceCommand.Unknown)
    }
}
