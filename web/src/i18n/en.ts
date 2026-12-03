/**
 * English is the source of truth for the UI copy.
 *
 * Every other locale file exports the exact same key set. Plural keys always carry all four
 * CLDR cardinal categories used by the supported languages (one, few, many, other); variants a
 * language does not use repeat its generic plural form so that all locales stay key-compatible.
 */

const simpleMessages = {
  // App shell, metadata and toasts.
  'app.description':
    'Energy-aware trip tracking, vehicle profiles and community road hazards.',
  'app.tagline': 'Driving companion',
  'app.pendingBadge': '{count} pending',
  'app.pendingAria': 'Hazard reports waiting to sync: {count}',
  'app.mapCredit': 'Map data © OpenStreetMap contributors.',
  'app.footerVersion':
    'Pekwaab v{version} · Offline mode shows cached data with timestamps.',
  'app.cacheCleared': 'Cached data cleared. Pending hazard reports were kept.',
  'app.cacheClearFailed': 'Could not clear all cached data.',
  'app.hazardConfirmed': 'Thanks — hazard confirmed.',
  'app.hazardDenied': 'Thanks — hazard marked as not there.',
  'app.hazardQueuedOffline':
    'Offline — hazard saved on this device and queued for sync.',
  'app.hazardReported': 'Hazard reported. Thanks for helping other drivers.',
  'app.hazardQueuedApi': 'The API is unreachable — hazard queued for sync.',

  // Shared words.
  'common.language': 'Language',
  'common.online': 'Online',
  'common.offline': 'Offline',
  'common.live': 'Live',
  'common.cached': 'Cached',
  'common.cancel': 'Cancel',
  'common.distance': 'Distance',
  'common.duration': 'Duration',
  'common.speed': 'Speed',
  'common.altitude': 'Altitude',
  'common.accuracy': 'Accuracy',
  'common.elevationGain': 'Elevation gain',
  'toast.dismiss': 'Dismiss notification',

  // Errors produced by the client (server messages are shown as returned).
  'error.cancelled': 'The request was cancelled.',
  'error.network': 'Cannot reach the Pekwaab API. Check that the server is running.',
  'error.requestFailed': 'Request failed with status {status}.',
  'error.invalidResponse': 'The API returned an invalid response.',
  'error.generic': 'Something went wrong. Please try again.',

  // Browser geolocation.
  'geo.denied': 'Location permission was denied. Allow location access and try again.',
  'geo.unavailable':
    'Your position is currently unavailable. Move to an open area and try again.',
  'geo.timeout': 'Timed out while waiting for a GPS fix. Still trying…',
  'geo.unsupported': 'Geolocation is not supported by this browser.',
  'geo.startFailed': 'Could not start GPS tracking in this browser.',
  'geo.readFailed': 'Could not read your position.',

  // Hazard kinds, panels and popups.
  'hazard.kind.accident': 'Accident',
  'hazard.kind.hazard': 'Hazard',
  'hazard.kind.pothole': 'Pothole',
  'hazard.kind.road_closure': 'Road closure',
  'hazard.kind.construction': 'Construction',
  'hazard.kind.stopped_vehicle': 'Stopped vehicle',
  'hazard.kind.flooding': 'Flooding',
  'hazard.kind.debris': 'Debris',
  'hazard.kind.animal': 'Animal',
  'hazards.loading': 'Loading hazards…',
  'hazards.unavailable': 'Hazards unavailable',
  'hazards.none': 'No hazards in view',
  'hazards.cachedAt': 'Cached {time}',
  'hazards.updatedAt': 'Updated {time}',
  'hazards.retryAria': 'Retry loading hazards',
  'hazards.offlineNoCache':
    'You are offline and no hazards have been cached for this area yet.',
  'hazardReport.title': 'Report a hazard',
  'hazardReport.closeAria': 'Close hazard report panel',
  'hazardReport.kind': 'Hazard kind',
  'hazardReport.send': 'Send report',
  'hazardReport.sending': 'Sending…',
  'hazardPopup.meta': '{time} · {confidence} confidence',
  'hazardPopup.votes': '{still} still there · {denied} not there',
  'hazardPopup.stillThere': 'Still there',
  'hazardPopup.notThere': 'Not there',
  'hazardPopup.confirmAria': 'Confirm this {kind} is still there',
  'hazardPopup.denyAria': 'Report this {kind} is not there',

  // Map, tiles and traffic.
  'map.ariaLabel': 'Map of your trip and reported road hazards',
  'map.attribution': 'contributors',
  'map.hazardMarker': 'Hazard: {kind}',
  'map.recenter': 'Recenter on my position',
  'map.recenterAria': 'Recenter map on my position',
  'map.zoomIn': 'Zoom in',
  'map.zoomOut': 'Zoom out',
  'map.closePopup': 'Close popup',
  'traffic.kind.jam': 'Traffic jam',
  'traffic.kind.weather': 'Weather',
  'traffic.offlineNoCache': 'Offline and no traffic cached for this area.',

  // Place search.
  'search.panel': 'Search places',
  'search.label': 'Search for a place',
  'search.placeholder': 'Fuel, charging, food…',
  'search.searching': 'Searching…',
  'search.empty': 'No places found.',
  'search.clear': 'Clear results',

  // Live tracker.
  'tracker.panel': 'Live tracker',
  'tracker.tracking': 'Tracking',
  'tracker.idle': 'Idle',
  'tracker.start': 'Start tracking',
  'tracker.stop': 'Stop tracking',
  'tracker.startAria': 'Start GPS tracking',
  'tracker.stopAria': 'Stop GPS tracking',
  'tracker.waitingFix': 'Waiting for the first GPS fix…',
  'tracker.noAltitude':
    'This browser does not report altitude, so energy estimates treat altitude as 0 m.',
  'tracker.liveEnergy': 'Live energy estimate',
  'tracker.onDevice': 'On-device',
  'tracker.updating': 'Updating',
  'tracker.emptyOffline':
    'Offline — waiting for GPS points and a saved vehicle profile.',
  'tracker.emptyCollecting': 'Collecting GPS points…',
  'tracker.emptyIdle': 'Start tracking to estimate energy.',
  'tracker.cachedEstimate': 'Cached estimate · updated {time}',
  'tracker.averageSpeed': 'Average speed',
  'tracker.breakdown': 'Rolling {rolling} · Aero {aero} · Grade {grade} · Aux {aux}',
  'tracker.fuelNote': 'Fuel {value}',

  // Vehicle profile.
  "hud.settings": "Indicators",
  "hud.details": "Details",
  "hud.hideDetails": "Hide details",
  "hud.next": "Next",
  "hud.noRoute": "Plan a route to see the next maneuver",
  "hud.eta": "ETA",
  "hud.time": "Time",
  "hud.start": "Start",
  "hud.stop": "Stop",
  "hud.driving": "Driving",
  'vehicle.panel': 'Vehicle profile',
  "vehicle.searchLabel": "Search vehicle model",
  "vehicle.searchPlaceholder": "Type a make or model",
  "vehicle.searchHint": "Select a model to pre-fill the technical fields.",
  "vehicle.onboardingTitle": "Set up your vehicle",
  "vehicle.onboardingLead": "Your vehicle comes first. Search the reference catalog or enter the numbers manually; the profile drives range, charging and tolls.",
  "vehicle.switch": "Switch vehicle",
  "vehicle.add": "Add vehicle",
  'vehicle.kindLabel': 'Vehicle kind',
  'vehicle.kind.electric': 'Electric',
  'vehicle.kind.combustion': 'Combustion',
  'vehicle.kind.hybrid': 'Hybrid',
  'vehicle.field.battery': 'Usable battery',
  'vehicle.field.referenceConsumption': 'Reference consumption',
  'vehicle.field.fuelConsumption': 'Fuel consumption',
  'vehicle.field.tank': 'Tank capacity',
  'vehicle.field.mass': 'Mass',
  'vehicle.field.dragArea': 'Drag area',
  'vehicle.field.soc': 'State of charge',
  'vehicle.reload': 'Reload',
  'vehicle.reloadAria': 'Reload vehicle profile from the API',
  'vehicle.save': 'Save profile',
  'vehicle.saving': 'Saving…',
  'vehicle.loadingHint': 'Loading the saved profile…',
  'vehicle.offlineHint': 'Offline — changes are stored on this device only.',
  'vehicle.filledHint': 'Leave fields empty when they do not apply to this vehicle.',
  'vehicle.emptyHint': 'No vehicle profile saved yet. Fill in the fields and save.',
  'vehicle.offlineCached':
    'Offline — using the profile saved on this device at {time}.',
  'vehicle.offlineNoProfile':
    'Offline — no vehicle profile is saved on this device yet.',
  'vehicle.apiEmptyCached':
    'The API has no saved profile. Showing the profile stored on this device at {time}. Save to upload it.',
  'vehicle.apiUnreachableCached':
    'API unreachable — using the profile saved on this device at {time}.',
  'vehicle.savedOnDevice':
    'Saved on this device. Reconnect and save again to upload it to the API.',
  'vehicle.saved': 'Vehicle profile saved.',
  'vehicle.savedOfflineAfterError':
    'The API is unreachable. Saved on this device only; save again when online to upload it.',
  'vehicle.error.number': 'Enter a valid number.',
  'vehicle.error.negative': 'Value cannot be negative.',
  'vehicle.error.max': 'Value must be at most {max}.',
  'vehicle.error.socRange': 'State of charge must be between 0 and 100.',

  // Offline downloads and sync.
  'offline.panel': 'Offline and sync',
  'offline.hazardReports': 'Hazard reports',
  'offline.nothingWaiting': 'Nothing waiting to sync',
  'offline.waiting': '{count} waiting to sync',
  'offline.offlineMap': 'Offline map',
  'offline.moveMap': 'Move the map to choose an area.',
  'offline.areaEstimate':
    'Current area: up to {count} tiles (zooms 11–15, max {max}).',
  'offline.downloadingArea': 'Downloading area…',
  'offline.downloadArea': 'Download the visible area',
  'offline.tilesProgress': '{done}/{total} tiles · {size}',
  'offline.storageUsed': 'Storage used: {used} of {quota}',
  'offline.routeMap': 'Route map',
  'offline.routeMapDescription':
    'Downloads tiles for the saved route corridor (zooms 11–15, up to {max} tiles).',
  'offline.downloading': 'Downloading…',
  'offline.downloadRoute': 'Download map for saved route',
  'offline.hazardsState': 'Hazards: {state}',
  'offline.stateNotLoaded': 'Not loaded',
  'offline.noSyncYet': 'No reports synced yet',
  'offline.lastSync': 'Last sync {time}',
  'offline.syncAria': 'Sync pending hazard reports now',
  'offline.syncing': 'Syncing…',
  'offline.syncNow': 'Sync now',
  'offline.cachedDescription': 'Cached map, hazards, route and vehicle profile.',
  'offline.clearCache': 'Clear cache',
  'offline.clearCacheAria': 'Clear cached data',
  'offline.pendingKept': 'Pending hazard reports are kept.',
  'offline.noArea': 'Move the map to the area you want to keep.',
  'offline.planRouteFirst': 'Plan and save a route first.',
  'offline.cacheUnsupported': 'This browser does not expose the Cache API.',
  'offline.areaTooLarge': 'This area is too large to cache.',
  'offline.routeTooShort': 'Plan a route before downloading its map.',
  'offline.downloadCancelled': 'Download cancelled.',
  // Offline library: downloads kept on the device and their removal.
  'offline.library.panel': 'Offline library',
  'offline.library.description': 'Downloads kept on this device.',
  'offline.library.total': 'Total on device: {size}',
  'offline.library.empty': 'Nothing downloaded yet.',
  'offline.library.emptyHint':
    'Download the visible map area or the map for a saved route and it will appear here.',
  'offline.library.listAria': 'Offline assets on this device',
  'offline.library.kind.mapArea': 'Map area',
  'offline.library.kind.route': 'Route',
  'offline.library.kind.hazards': 'Hazards',
  'offline.library.kind.traffic': 'Traffic',
  'offline.library.kind.other': 'Other',
  'offline.library.tiles': '{count} tiles',
  'offline.library.lastUsed': 'Last used {relative} · {absolute}',
  'offline.library.delete': 'Delete',
  'offline.library.deleteAria': 'Delete {label} from the offline library',
  'offline.library.deleteTitle': 'Delete {label}?',
  'offline.library.deleteIntro': 'These items will be removed from this device:',
  'offline.library.deleteTotal': 'Total freed: {size}',
  'offline.library.deleteRoutes': 'Routes that depend on this will be removed too:',
  'offline.library.deleteWarnings': 'Warnings',
  'offline.library.deleteConfirm': 'Delete',
  'offline.library.deleting': 'Deleting…',
  'offline.library.closeAria': 'Close delete confirmation',
  'offline.library.planFailed': 'Could not work out what would be removed. Try again.',
  'offline.library.deleted': 'Removed from this device · {size} freed',
  'offline.library.mapNear': 'Map near {coordinates}',
  'offline.library.routeTo': 'Route to {destination}',
  'offline.library.routeCorridor': 'Map along the route to {destination}',
  'offlineQueue.unavailable': 'IndexedDB is not available in this browser.',
  'offlineQueue.openFailed': 'Could not open the offline report database.',
  'offlineQueue.blocked': 'The offline report database is blocked by another tab.',
  'offlineQueue.requestFailed': 'An offline database request failed.',
  'offlineQueue.transactionFailed': 'An offline database transaction failed.',
  'offlineQueue.transactionAborted': 'An offline database transaction was aborted.',

  // Route planner.
  'route.panel': 'Route',
  'route.origin': 'Origin',
  'route.destination': 'Destination',
  'route.latitude': 'Latitude',
  'route.longitude': 'Longitude',
  'route.useCurrentLocation': 'Use current location',
  'route.useCurrentLocationAria': 'Use the latest GPS fix as the route origin',
  'route.waitingOrigin': 'Waiting for the first GPS fix to set the origin…',
  'route.usingFix': 'Using the latest GPS fix from {time}.',
  'route.typeOrigin': 'Type an origin, or start tracking to get a GPS fix.',
  'route.typeOriginOrFix': 'Type an origin, or use the last GPS fix from {time}.',
  'route.offline':
    'Offline — reconnect to plan a new route. The last cached plan stays visible below.',
  'route.plan': 'Plan route',
  'route.planning': 'Planning route…',
  'route.planningDetail':
    'Planning the route, then estimating energy and charging stops…',
  'route.showingCachedSuffix': 'Showing the cached route saved {time}.',
  'route.offlineCached':
    'Offline — showing the plan cached on this device at {time}. Energy and charging are not recalculated offline.',
  'route.planned': 'Planned route',
  'route.clear': 'Clear route',
  'route.clearAria': 'Clear the planned route',
  'route.avgSpeed': 'Avg speed',
  'route.lessThanMinute': '< 1 min',
  'route.energy': 'Route energy',
  'route.estimateUnavailable': 'The energy estimate is unavailable for this route.',
  'route.socAfter': 'Battery on arrival',
  'route.noAltitude':
    'The router returned no altitude, so the energy estimate assumes a flat road.',
  'route.socHint':
    'Battery on arrival is available for electric vehicles with a saved battery capacity and state of charge.',
  'route.chargingPlan': 'Charging plan',
  'route.chargingNeedsEstimate': 'Charging stops need a route energy estimate.',
  'route.chargingUnavailable': 'No charging plan is available for this route.',
  'route.chargingNotNeeded':
    'No charging needed — the route is within the current range.',
  "route.tolls": "Tolls",
  "route.tollPlazas": "toll plazas",
  "route.tollUnknown": "to confirm",
  "route.tollUnknownHint": "price to confirm",
  'route.chargingInfeasible':
    'Not feasible with the current state of charge, reserve and stations along this route.',
  'route.chargeStop': 'Charge {duration} · battery {arrival} → {departure}',
  'route.totalChargeTime': 'Total charge time {duration}.',
  'route.footer':
    'Route, energy and charging are computed by the Pekwaab API. Offline mode shows the last cached plan with its timestamp.',
  'route.cachedSaved': 'Cached result saved {time}',
  'route.liveFetched': 'Live result fetched {time}',
  'route.tooShort': 'The route is too short to estimate energy.',
  'route.chargingElectricOnly':
    'Charging planning is only available for electric vehicles.',
  'route.chargingProfile': 'Save a vehicle profile to plan charging stops.',
  'route.estimateProfile':
    'Save a vehicle profile to estimate energy for this route.',
  'route.field.originLat': 'origin latitude',
  'route.field.originLon': 'origin longitude',
  'route.field.destinationLat': 'destination latitude',
  'route.field.destinationLon': 'destination longitude',
  'route.error.required': 'Enter the {field}.',
  'route.error.number': 'Enter a valid number for the {field}.',
  'route.error.range': 'The {field} must be between {min} and {max}.',

  // Units that Intl.NumberFormat cannot format.
  'unit.wh': 'Wh',
  'unit.kwh': 'kWh',
  'unit.whPerKm': 'Wh/km',
  'unit.liters': 'L',
  'unit.litersPer100Km': 'L/100 km',
  'unit.kg': 'kg',
  'unit.squareMeters': 'm²',
  'unit.percent': '%',
  'route.steps': 'Directions',
  'route.step.depart': 'Depart',
  'route.step.arrive': 'Arrive at destination',
  'route.step.continue': 'Continue',
  'route.step.turn': 'Turn',
  'route.step.merge': 'Merge',
  'route.step.fork': 'Keep at the fork',
  'route.step.roundabout': 'Take the roundabout',
  'route.step.ramp': 'Take the ramp',
  'route.step.newName': 'Continue',
  'route.step.unknown': 'Continue',
  'route.direction.left': 'left',
  'route.direction.right': 'right',
  'route.direction.slightLeft': 'slightly left',
  'route.direction.slightRight': 'slightly right',
  'route.direction.sharpLeft': 'sharply left',
  'route.direction.sharpRight': 'sharply right',
  'route.direction.straight': 'straight',
  'route.direction.uTurn': 'U-turn',
  'route.step.onto': 'onto {road}',
  'route.step.none': 'This route has no turn instructions.',
  'alerts.ahead': '{kind} ahead · {distance}',
  'alerts.mute': 'Mute hazard alerts',
  'alerts.unmute': 'Unmute hazard alerts',
  'alerts.aria': 'Hazard alert',
  'upcoming.title': 'Next stops',
  'upcoming.fuel': 'Fuel',
  'upcoming.charging': 'Charging',
  'upcoming.lodging': 'Sleep',
  'upcoming.food': 'Food',
  'upcoming.restroom': 'Restroom',
  'upcoming.planned': 'Planned stop',
  'upcoming.empty': 'No stops found along this route.',
  'upcoming.add': 'Add {name} as the next stop',
  'upcoming.added': '{name} is now your next stop.',
  'common.loading': 'Loading…',
  'map.locationUnavailable': 'Location unavailable',
  'map.locationDeniedHelp': "Location is blocked for this site. Open the browser's site settings (lock icon) → Location → Allow, then try again.",
  'map.locationWaiting': 'Waiting for a GPS fix…',
  'map.locationAria': 'Show my location or explain why it is unavailable',
  'map.tryAgain': 'Try again',
  'map.close': 'Close',
  'p2p.peers': '{count} nearby drivers',
  'p2p.aria': 'Peer-to-peer swarm',
  'bookmarks.title': 'Saved places',
  'bookmarks.save': 'Save current location',
  'bookmarks.empty': 'No saved places yet.',
  'bookmarks.delete': 'Delete {name}',
  'bookmarks.saved': 'Saved {name}.',
  'bookmarks.needFix': 'Waiting for a GPS fix to save this location.',
  'bookmarks.syncError': 'Saved locally; it will sync when online.',
  'bookmarks.defaultName': 'Saved place',
} as const;

export const PLURAL_BASES = [
  'app.synced',
  'hazards.count',
  'offline.failedReports',
] as const;

export const PLURAL_CATEGORIES = ['one', 'few', 'many', 'other'] as const;

export type PluralBase = (typeof PLURAL_BASES)[number];
export type PluralCategory = (typeof PLURAL_CATEGORIES)[number];
export type PluralKey = `${PluralBase}.${PluralCategory}`;
export type SimpleKey = keyof typeof simpleMessages;
export type TranslationKey = SimpleKey | PluralKey;
export type TranslationParams = Record<string, string | number>;
export type LocaleMessages = Record<TranslationKey, string>;
export type Translate = (key: SimpleKey, params?: TranslationParams) => string;
export type TranslatePlural = (
  base: PluralBase,
  count: number,
  params?: TranslationParams,
) => string;

const pluralMessages: Record<PluralKey, string> = {
  'app.synced.one': 'Synced {count} queued hazard report.',
  'app.synced.few': 'Synced {count} queued hazard reports.',
  'app.synced.many': 'Synced {count} queued hazard reports.',
  'app.synced.other': 'Synced {count} queued hazard reports.',
  'hazards.count.one': '{count} hazard in view',
  'hazards.count.few': '{count} hazards in view',
  'hazards.count.many': '{count} hazards in view',
  'hazards.count.other': '{count} hazards in view',
  'offline.failedReports.one':
    '{count} report stopped after {attempts} attempts. Use Sync now to retry manually.',
  'offline.failedReports.few':
    '{count} reports stopped after {attempts} attempts. Use Sync now to retry manually.',
  'offline.failedReports.many':
    '{count} reports stopped after {attempts} attempts. Use Sync now to retry manually.',
  'offline.failedReports.other':
    '{count} reports stopped after {attempts} attempts. Use Sync now to retry manually.',
};

export const en: LocaleMessages = { ...simpleMessages, ...pluralMessages };

export default en;
