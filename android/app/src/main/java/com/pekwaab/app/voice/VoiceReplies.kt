package com.pekwaab.app.voice

import com.pekwaab.app.data.repo.TrackingState
import java.util.Locale

/** Spoken answers for the "Conversar" screen. Pure so it can be reused and tested. */
object VoiceReplies {

    fun status(state: TrackingState): String {
        if (!state.tracking) {
            return "O monitoramento está parado. Diga iniciar para começar a gravar a viagem."
        }
        val parts = mutableListOf<String>()
        parts += "Monitorando a ${number(state.speedKmh)} quilômetros por hora"
        state.altitudeM?.let { parts += "altitude ${number(it)} metros" }
        parts += "distância ${kilometers(state.distanceM)}"
        state.estimate?.let { estimate ->
            parts += "consumo estimado ${number(estimate.energyWh)} watts-hora"
            estimate.fuelLiters?.let { parts += "combustível ${number(it)} litros" }
        }
        parts += "${state.pointCount} pontos gravados"
        return parts.joinToString(separator = ", ") + "."
    }

    fun hazardReported(displayName: String): String =
        "Risco de $displayName registrado na sua localização."

    fun hazardQueued(displayName: String): String =
        "Risco de $displayName salvo no aparelho. Vou enviar quando houver conexão."

    fun hazardFailed(reason: String): String = "Não consegui registrar o risco: $reason"

    fun locationUnavailable(): String =
        "Preciso da sua localização. Verifique a permissão de localização e tente de novo."

    fun trackingStarted(): String = "Monitoramento iniciado."

    fun trackingStopped(): String = "Monitoramento encerrado."

    fun trackingNeedsPermission(): String =
        "Preciso da permissão de localização para iniciar o monitoramento."

    fun notUnderstood(text: String): String =
        "Não entendi \"$text\". Tente dizer: buraco, acidente, alagamento, iniciar, parar ou status."

    private fun number(value: Double): String =
        String.format(Locale.US, "%.1f", value)

    private fun kilometers(meters: Double): String =
        String.format(Locale.US, "%.2f quilômetros", meters / 1000.0)
}
