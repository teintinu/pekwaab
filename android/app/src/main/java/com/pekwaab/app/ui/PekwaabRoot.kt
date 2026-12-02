package com.pekwaab.app.ui

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.Call
import androidx.compose.material.icons.filled.Place
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringArrayResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.pekwaab.app.R
import com.pekwaab.app.i18n.AppLocale
import com.pekwaab.app.ui.drive.DriveScreen
import com.pekwaab.app.ui.hazards.HazardsScreen
import com.pekwaab.app.ui.map.MapScreen
import com.pekwaab.app.ui.obd2.Obd2Screen
import com.pekwaab.app.ui.route.RouteScreen
import com.pekwaab.app.ui.vehicle.VehicleScreen
import com.pekwaab.app.ui.voice.ConversarScreen

private data class PekwaabTab(@StringRes val labelRes: Int, val icon: ImageVector)

private val tabs = listOf(
    PekwaabTab(R.string.nav_drive, Icons.Filled.PlayArrow),
    PekwaabTab(R.string.nav_route, Icons.Filled.Search),
    PekwaabTab(R.string.nav_map, Icons.Filled.Place),
    PekwaabTab(R.string.nav_vehicle, Icons.Filled.Settings),
    PekwaabTab(R.string.nav_hazards, Icons.Filled.Warning),
    PekwaabTab(R.string.nav_voice, Icons.Filled.Call),
    PekwaabTab(R.string.nav_obd2, Icons.Filled.Build),
)

/** App shell: seven tabs over the shared repositories, plus the language picker. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PekwaabRoot() {
    var selected by rememberSaveable { mutableIntStateOf(0) }
    var languageDialogOpen by rememberSaveable { mutableStateOf(false) }
    val container = LocalPekwaab.current
    val online by container.connectivity.online.collectAsStateWithLifecycle()
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.app_name)) },
                actions = {
                    IconButton(onClick = { languageDialogOpen = true }) {
                        Icon(
                            Icons.Filled.Settings,
                            contentDescription = stringResource(R.string.language_change),
                        )
                    }
                },
            )
        },
        bottomBar = {
            NavigationBar {
                tabs.forEachIndexed { index, tab ->
                    val label = stringResource(tab.labelRes)
                    NavigationBarItem(
                        selected = selected == index,
                        onClick = { selected = index },
                        icon = { Icon(tab.icon, contentDescription = label) },
                        label = { Text(label) },
                    )
                }
            }
        },
    ) { innerPadding ->
        Column(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
            if (!online) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(MaterialTheme.colorScheme.secondary)
                        .padding(8.dp),
                ) {
                    Text(
                        stringResource(R.string.offline_banner),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSecondary,
                    )
                }
            }
            Box(modifier = Modifier.fillMaxSize().weight(1f)) {
                when (selected) {
                    0 -> DriveScreen()
                    1 -> RouteScreen()
                    2 -> MapScreen(onOpenRoute = { selected = 1 })
                    3 -> VehicleScreen()
                    4 -> HazardsScreen()
                    5 -> ConversarScreen()
                    else -> Obd2Screen()
                }
            }
        }
    }

    if (languageDialogOpen) {
        LanguageDialog(onDismiss = { languageDialogOpen = false })
    }
}

@Composable
private fun LanguageDialog(onDismiss: () -> Unit) {
    val context = LocalContext.current
    val names = stringArrayResource(R.array.language_names)
    val tags = AppLocale.supportedTags
    var selected by remember { mutableStateOf(AppLocale.savedTag(context)) }

    fun choose(tag: String) {
        selected = tag
        AppLocale.set(context, tag)
        onDismiss()
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.language_title)) },
        text = {
            Column(
                modifier = Modifier
                    .heightIn(max = 420.dp)
                    .verticalScroll(rememberScrollState()),
            ) {
                LanguageOption(
                    label = stringResource(R.string.language_system_default),
                    selected = selected == AppLocale.SYSTEM_DEFAULT,
                    onClick = { choose(AppLocale.SYSTEM_DEFAULT) },
                )
                tags.forEachIndexed { index, tag ->
                    LanguageOption(
                        label = names.getOrElse(index) { tag },
                        selected = selected == tag,
                        onClick = { choose(tag) },
                    )
                }
            }
        },
        confirmButton = {},
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(stringResource(R.string.action_cancel))
            }
        },
    )
}

@Composable
private fun LanguageOption(label: String, selected: Boolean, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        RadioButton(selected = selected, onClick = null)
        Text(label, style = MaterialTheme.typography.bodyLarge)
    }
}
