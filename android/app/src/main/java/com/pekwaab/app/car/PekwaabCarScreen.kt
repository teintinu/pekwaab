package com.pekwaab.app.car

import androidx.car.app.CarContext
import androidx.car.app.Screen
import androidx.car.app.model.Header
import androidx.car.app.model.ItemList
import androidx.car.app.model.ListTemplate
import androidx.car.app.model.Row
import androidx.car.app.model.Template
import androidx.car.app.navigation.model.MapWithContentTemplate
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import com.pekwaab.app.PekwaabApplication
import com.pekwaab.app.ui.formatClock
import com.pekwaab.app.ui.formatNumber
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

/**
 * Placeholder navigation screen for Android Auto.
 *
 * Shows the current speed, the nearby hazard count and the offline queue size. It keeps working
 * without connectivity: speed comes from the GPS session and hazards/pending numbers come from the
 * local cache, explicitly labelled when cached.
 */
class PekwaabCarScreen(carContext: CarContext) : Screen(carContext) {

    private val container = (carContext.applicationContext as PekwaabApplication).container
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private var speedKmh: Double = 0.0
    private var hazardCount: Int = 0
    private var hazardsFromCache = false
    private var hazardsCachedAtMs: Long? = null
    private var pendingReports: Int = 0
    private var online = true

    init {
        lifecycle.addObserver(object : DefaultLifecycleObserver {
            override fun onDestroy(owner: LifecycleOwner) {
                scope.cancel()
            }
        })
        scope.launch {
            container.trackingRepository.state.collect { state ->
                speedKmh = state.speedKmh
                invalidate()
            }
        }
        scope.launch {
            container.hazardsRepository.snapshot.collect { snapshot ->
                hazardCount = snapshot.hazards.size
                hazardsFromCache = snapshot.fromCache
                hazardsCachedAtMs = snapshot.cachedAtMs
                invalidate()
            }
        }
        scope.launch {
            container.hazardsRepository.pendingCountFlow().collect { count ->
                pendingReports = count
                invalidate()
            }
        }
        scope.launch {
            container.connectivity.online.collect { isOnline ->
                online = isOnline
                invalidate()
            }
        }
        scope.launch {
            // Offline start: fill the screen from the Room cache.
            container.hazardsRepository.loadCached()
            container.trackingRepository.cachedEstimate()
        }
    }

    override fun onGetTemplate(): Template {
        val hazardText = when {
            hazardsFromCache && hazardsCachedAtMs != null ->
                "$hazardCount (cache de ${formatClock(hazardsCachedAtMs!!)})"

            else -> hazardCount.toString()
        }
        val list = ListTemplate.Builder()
            .setHeader(Header.Builder().setTitle("Pekwaab").build())
            .setSingleList(
                ItemList.Builder()
                    .addItem(
                        Row.Builder()
                            .setTitle("Velocidade")
                            .addText("${formatNumber(speedKmh)} km/h")
                            .build(),
                    )
                    .addItem(
                        Row.Builder()
                            .setTitle("Riscos próximos")
                            .addText(hazardText)
                            .build(),
                    )
                    .addItem(
                        Row.Builder()
                            .setTitle("Relatos na fila")
                            .addText(pendingReports.toString())
                            .build(),
                    )
                    .addItem(
                        Row.Builder()
                            .setTitle(if (online) "Conectado" else "Sem conexão")
                            .addText(if (online) "dados ao vivo" else "usando cache local")
                            .build(),
                    )
                    .build(),
            )
            .build()
        return MapWithContentTemplate.Builder()
            .setContentTemplate(list)
            .build()
    }
}
