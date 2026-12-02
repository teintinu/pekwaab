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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.pekwaab.app.R
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.i18n.asString
import com.pekwaab.app.ui.LocalPekwaab
import com.pekwaab.app.util.hasAudioPermission
import com.pekwaab.app.voice.VoiceAssistant

/**
 * "Talk": push-to-talk voice interaction.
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
    var permissionError by remember { mutableStateOf<UiText?>(null) }

    val audioPermissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            assistant.startListening()
        } else {
            permissionError = UiText.Res(R.string.voice_permission_needed)
            viewModel.reportError(UiText.Res(R.string.voice_error_permission))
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

    val replyText = state.reply?.asString().orEmpty()
    LaunchedEffect(state.replyId) {
        if (state.replyId > 0L && replyText.isNotBlank()) {
            assistant.speak(replyText)
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.voice_title), style = MaterialTheme.typography.headlineMedium)
        Text(
            stringResource(R.string.voice_subtitle),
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
                                permissionError = null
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
                    stringResource(
                        if (listening) R.string.voice_listening else R.string.voice_hold_to_talk,
                    ),
                    color = Color.White,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                )
            }
        }

        if (state.transcript.isNotBlank()) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(
                        stringResource(R.string.voice_you_said),
                        style = MaterialTheme.typography.labelMedium,
                    )
                    Text(state.transcript, style = MaterialTheme.typography.bodyLarge)
                }
            }
        }
        if (replyText.isNotBlank()) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(stringResource(R.string.app_name), style = MaterialTheme.typography.labelMedium)
                    Text(replyText, style = MaterialTheme.typography.bodyLarge)
                }
            }
        }
        val errorText = permissionError?.asString() ?: speechError ?: state.error?.asString()
        errorText?.let { message ->
            Text(message, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodyMedium)
        }

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(stringResource(R.string.voice_examples), style = MaterialTheme.typography.titleSmall)
                Text(stringResource(R.string.voice_example_pothole), style = MaterialTheme.typography.bodyMedium)
                Text(stringResource(R.string.voice_example_accident), style = MaterialTheme.typography.bodyMedium)
                Text(stringResource(R.string.voice_example_flooding), style = MaterialTheme.typography.bodyMedium)
                Text(stringResource(R.string.voice_example_start_stop), style = MaterialTheme.typography.bodyMedium)
                Text(stringResource(R.string.voice_example_status), style = MaterialTheme.typography.bodyMedium)
                Text(
                    stringResource(R.string.voice_offline_note),
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}
