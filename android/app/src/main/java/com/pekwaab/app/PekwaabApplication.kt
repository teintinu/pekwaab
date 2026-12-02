package com.pekwaab.app

import android.app.Application
import android.content.Context
import com.pekwaab.app.data.ConnectivityMonitor
import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.local.PekwaabDatabase
import com.pekwaab.app.data.map.MapTileCache
import com.pekwaab.app.data.map.OfflineMapDownloader
import com.pekwaab.app.data.obd2.Obd2Repository
import com.pekwaab.app.data.obd2.TelemetrySync
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.PlacesRepository
import com.pekwaab.app.data.repo.RouteRepository
import com.pekwaab.app.data.repo.TrafficRepository
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.data.repo.VehicleRepository
import com.pekwaab.app.data.sync.HazardSyncWorker
import com.pekwaab.app.i18n.AppLocale
import com.pekwaab.app.ui.drive.HazardAlertAnnouncer
import com.pekwaab.app.voice.VoiceCommandParser

/**
 * Manual dependency container.
 *
 * v0.0.1 keeps wiring explicit instead of introducing a DI framework: one HTTP client, one Room
 * database, one set of repositories and one parser, shared by the Compose UI and the car screen.
 */
class AppContainer(context: Context) {
    private val appContext = context.applicationContext
    private val database = PekwaabDatabase.get(appContext)

    val connectivity: ConnectivityMonitor = ConnectivityMonitor(appContext)
    val api: PekwaabApi = PekwaabApi()
    val vehicleRepository: VehicleRepository =
        VehicleRepository(api, database.cacheDao(), PekwaabApi.PekwaabJson)
    val hazardsRepository: HazardsRepository =
        HazardsRepository(appContext, api, database.cacheDao())
    val trackingRepository: TrackingRepository =
        TrackingRepository(appContext, api, database.cacheDao(), PekwaabApi.PekwaabJson)
    val routeRepository: RouteRepository =
        RouteRepository(api, database.cacheDao(), PekwaabApi.PekwaabJson)
    val trafficRepository: TrafficRepository =
        TrafficRepository(api, database.cacheDao())
    val placesRepository: PlacesRepository = PlacesRepository(api)
    /** osmdroid cache and downloader, created on first Map-tab access. */
    val mapTileCache: MapTileCache by lazy { MapTileCache(appContext) }
    val offlineMapDownloader: OfflineMapDownloader by lazy { OfflineMapDownloader(mapTileCache) }
    val obd2Repository: Obd2Repository = Obd2Repository(appContext)

    /** Spoken proximity alerts, kept outside the Drive screen so they survive tab changes. */
    val hazardAlertAnnouncer: HazardAlertAnnouncer = HazardAlertAnnouncer(appContext)
    val telemetrySync: TelemetrySync = TelemetrySync(
        api = api,
        obd2State = obd2Repository.state,
        online = connectivity.online,
        // The standard PIDs cannot read an EV state of charge, so the profile's last value is
        // uploaded with the adapter's speed/RPM/voltage readings. The cache avoids a request when
        // the profile is already local; otherwise the saved backend profile is fetched once.
        socProvider = {
            vehicleRepository.cached().profile?.batterySocPercent
                ?: vehicleRepository.load().profile?.batterySocPercent
        },
    )
    val voiceCommandParser: VoiceCommandParser = VoiceCommandParser()

    init {
        telemetrySync.start()
        // Flush anything queued while the app was offline.
        HazardSyncWorker.enqueue(appContext)
    }
}

class PekwaabApplication : Application() {
    lateinit var container: AppContainer
        private set

    /** Makes application-context resources follow the saved in-app language from the first launch. */
    override fun attachBaseContext(base: Context) {
        super.attachBaseContext(AppLocale.wrap(base))
    }

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(this)
    }
}
