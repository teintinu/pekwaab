package com.pekwaab.app.ui.voice

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Call
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.util.hasAudioPermission
import com.pekwaab.app.voice.VoiceAssistant

/**
 * "Conversar": push-to-talk voice interaction.
 *
 * The transcript is interpreted by `VoiceCommandParser` and the answer is spoken with text to
 * speech. Recognized commands: report pothole/accident/flooding, start/stop tracking, read status.
 */
@Composable
fun ConversarScreen() {
    val container = LocalPekwaab.current
    val viewModel: ConversarViewModel = viewModel(
        factory = remember(container) { ConversarViewModel.factory(container) },
    )
    val state by viewModel.state.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val assistant = remember { VoiceAssistant(context) }
    var listening by remember { mutableStateOf(false) }
    var speechError by remember { mutableStateOf<String?>(null) }

    val audioPermissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            assistant.startListening()
        } else {
            speechError = "Permissão de microfone necessária para conversar"
            viewModel.reportError("Permissão de microfone necessária")
        }
    }

    DisposableEffect(assistant) {
        assistant.onTranscript = viewModel::handleUtterance
        assistant.onListeningChanged = { listening = it }
        assistant.onSpeechError = { message -> speechError = message }
        onDispose {
            assistant.onTranscript = {}
            assistant.onSpeechError = {}
            assistant.onListeningChanged = {}
            assistant.destroy()
        }
    }

    LaunchedEffect(state.replyId) {
        if (state.replyId > 0L && state.reply.isNotBlank()) {
            assistant.speak(state.reply)
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("Conversar", style = MaterialTheme.typography.headlineMedium)
        Text(
            "Segure o botão e fale: buraco, acidente, alagamento, iniciar, parar ou status.",
            style = MaterialTheme.typography.bodyMedium,
        )

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(150.dp)
                .clip(RoundedCornerShape(24.dp))
                .background(
                    if (listening) MaterialTheme.colorScheme.secondary else MaterialTheme.colorScheme.primary,
                )
                .pointerInput(assistant) {
                    detectTapGestures(
                        onPress = {
                            if (!context.hasAudioPermission()) {
                                audioPermissionLauncher.launch(Manifest.permission.RECORD_AUDIO)
                            } else {
                                speechError = null
                                assistant.startListening()
                            }
                            tryAwaitRelease()
                            assistant.stopListening()
                        },
                    )
                },
            contentAlignment = Alignment.Center,
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Icon(Icons.Filled.Call, contentDescription = null, tint = Color.White)
                Text(
                    if (listening) "Ouvindo…" else "Segure para falar",
                    color = Color.White,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                )
            }
        }

        if (state.transcript.isNotBlank()) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text("Você disse", style = MaterialTheme.typography.labelMedium)
                    Text(state.transcript, style = MaterialTheme.typography.bodyLarge)
                }
            }
        }
        if (state.reply.isNotBlank()) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text("Pekwaab", style = MaterialTheme.typography.labelMedium)
                    Text(state.reply, style = MaterialTheme.typography.bodyLarge)
                }
            }
        }
        (speechError ?: state.error)?.let { message ->
            Text(message, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodyMedium)
        }

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text("Exemplos", style = MaterialTheme.typography.titleSmall)
                Text("“buraco na via”", style = MaterialTheme.typography.bodyMedium)
                Text("“tem um acidente”", style = MaterialTheme.typography.bodyMedium)
                Text("“alagamento aqui”", style = MaterialTheme.typography.bodyMedium)
                Text("“iniciar” / “parar”", style = MaterialTheme.typography.bodyMedium)
                Text("“status”", style = MaterialTheme.typography.bodyMedium)
                Text(
                    "Sem conexão, o relato fica salvo no aparelho e é enviado automaticamente depois.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}
