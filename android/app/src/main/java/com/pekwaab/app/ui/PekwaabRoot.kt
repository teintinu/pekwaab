package com.pekwaab.app.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.Call
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.compose.ui.graphics.vector.ImageVector
import com.pekwaab.app.ui.drive.DriveScreen
import com.pekwaab.app.ui.hazards.HazardsScreen
import com.pekwaab.app.ui.obd2.Obd2Screen
import com.pekwaab.app.ui.route.RouteScreen
import com.pekwaab.app.ui.vehicle.VehicleScreen
import com.pekwaab.app.ui.voice.ConversarScreen

private data class PekwaabTab(val label: String, val icon: ImageVector)

private val tabs = listOf(
    PekwaabTab("Dirigir", Icons.Filled.PlayArrow),
    PekwaabTab("Rota", Icons.Filled.Search),
    PekwaabTab("Veículo", Icons.Filled.Settings),
    PekwaabTab("Riscos", Icons.Filled.Warning),
    PekwaabTab("Conversar", Icons.Filled.Call),
    PekwaabTab("OBD-II", Icons.Filled.Build),
)

/** App shell: six tabs over the shared repositories. */
@Composable
fun PekwaabRoot() {
    var selected by rememberSaveable { mutableIntStateOf(0) }
    val container = LocalPekwaab.current
    val online by container.connectivity.online.collectAsStateWithLifecycle()
    Scaffold(
        bottomBar = {
            NavigationBar {
                tabs.forEachIndexed { index, tab ->
                    NavigationBarItem(
                        selected = selected == index,
                        onClick = { selected = index },
                        icon = { Icon(tab.icon, contentDescription = tab.label) },
                        label = { Text(tab.label) },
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
                        "Sem conexão — mostrando dados em cache",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSecondary,
                    )
                }
            }
            Box(modifier = Modifier.fillMaxSize().weight(1f)) {
                when (selected) {
                    0 -> DriveScreen()
                    1 -> RouteScreen()
                    2 -> VehicleScreen()
                    3 -> HazardsScreen()
                    4 -> ConversarScreen()
                    else -> Obd2Screen()
                }
            }
        }
    }
}
