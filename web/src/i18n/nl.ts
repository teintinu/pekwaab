import type { LocaleMessages } from './en';

const nl = {
  'app.description':
    'Energiebewust ritten bijhouden, voertuigprofielen en gevaren op de weg van de community.',
  'app.tagline': 'Rijmaatje',
  'app.pendingBadge': '{count} in wachtrij',
  'app.pendingAria': 'Gevarenmeldingen wachten op synchronisatie: {count}',
  'app.mapCredit': 'Kaartgegevens © OpenStreetMap-bijdragers.',
  'app.footerVersion':
    'Pekwaab v{version} · Offline modus toont gecachte gegevens met tijdstempel.',
  'app.cacheCleared':
    'Gecachte gegevens gewist. Openstaande gevarenmeldingen zijn bewaard.',
  'app.cacheClearFailed': 'Kon niet alle gecachte gegevens wissen.',
  'app.hazardConfirmed': 'Bedankt — gevaar bevestigd.',
  'app.hazardDenied': 'Bedankt — gevaar gemarkeerd als niet meer aanwezig.',
  'app.hazardQueuedOffline':
    'Offline — gevaar op dit apparaat opgeslagen en in wachtrij voor synchronisatie.',
  'app.hazardReported':
    'Gevaar gemeld. Bedankt voor het helpen van andere bestuurders.',
  'app.hazardQueuedApi':
    'De API is niet bereikbaar — gevaar in wachtrij voor synchronisatie.',

  'common.language': 'Taal',
  'common.online': 'Verbonden',
  'common.offline': 'Geen verbinding',
  'common.live': 'Actueel',
  'common.cached': 'Uit cache',
  'common.cancel': 'Annuleren',
  'common.distance': 'Afstand',
  'common.duration': 'Duur',
  'common.speed': 'Snelheid',
  'common.altitude': 'Hoogte',
  'common.accuracy': 'Nauwkeurigheid',
  'common.elevationGain': 'Hoogtewinst',
  'toast.dismiss': 'Melding sluiten',

  'error.cancelled': 'Het verzoek is geannuleerd.',
  'error.network':
    'Kan de Pekwaab-API niet bereiken. Controleer of de server draait.',
  'error.requestFailed': 'Het verzoek is mislukt met status {status}.',
  'error.invalidResponse': 'De API gaf een ongeldig antwoord.',
  'error.generic': 'Er is iets misgegaan. Probeer het opnieuw.',

  'geo.denied':
    'Locatietoegang is geweigerd. Sta locatietoegang toe en probeer het opnieuw.',
  'geo.unavailable':
    'Je positie is momenteel niet beschikbaar. Ga naar een open plek en probeer het opnieuw.',
  'geo.timeout':
    'Time-out bij het wachten op een gps-fix. We blijven het proberen…',
  'geo.unsupported': 'Deze browser ondersteunt geen geolocatie.',
  'geo.startFailed': 'Kon gps-tracking niet starten in deze browser.',
  'geo.readFailed': 'Kon je positie niet lezen.',

  'hazard.kind.accident': 'Ongeluk',
  'hazard.kind.hazard': 'Gevaar',
  'hazard.kind.pothole': 'Kuilen',
  'hazard.kind.road_closure': 'Wegafsluiting',
  'hazard.kind.construction': 'Werkzaamheden',
  'hazard.kind.stopped_vehicle': 'Stilstaand voertuig',
  'hazard.kind.flooding': 'Overstroming',
  'hazard.kind.debris': 'Brokstukken',
  'hazard.kind.animal': 'Dier',
  'hazards.loading': 'Gevaren laden…',
  'hazards.unavailable': 'Gevaren niet beschikbaar',
  'hazards.none': 'Geen gevaren in beeld',
  'hazards.cachedAt': 'Gecacht om {time}',
  'hazards.updatedAt': 'Bijgewerkt om {time}',
  'hazards.retryAria': 'Gevaren opnieuw laden',
  'hazards.offlineNoCache':
    'Je bent offline en voor dit gebied zijn nog geen gevaren gecacht.',
  'hazardReport.title': 'Gevaar melden',
  'hazardReport.closeAria': 'Paneel voor gevaarmelding sluiten',
  'hazardReport.kind': 'Soort gevaar',
  'hazardReport.send': 'Melding versturen',
  'hazardReport.sending': 'Versturen…',
  'hazardPopup.meta': '{time} · {confidence} betrouwbaarheid',
  'hazardPopup.votes': '{still} nog aanwezig · {denied} niet meer aanwezig',
  'hazardPopup.stillThere': 'Nog aanwezig',
  'hazardPopup.notThere': 'Niet meer aanwezig',
  'hazardPopup.confirmAria':
    'Bevestigen dat dit gevaar ({kind}) nog aanwezig is',
  'hazardPopup.denyAria':
    'Melden dat dit gevaar ({kind}) niet meer aanwezig is',

  'map.ariaLabel': 'Kaart van je rit en gemelde gevaren op de weg',
  'map.attribution': 'bijdragers',
  'map.hazardMarker': 'Gevaar: {kind}',
  'map.recenter': 'Op mijn positie centreren',
  'map.recenterAria': 'Kaart op mijn positie centreren',
  'map.zoomIn': 'Inzoomen',
  'map.zoomOut': 'Uitzoomen',
  'map.closePopup': 'Venster sluiten',
  'traffic.kind.jam': 'File',
  'traffic.kind.weather': 'Weer',
  'traffic.offlineNoCache':
    'Offline en geen verkeer gecacht voor dit gebied.',

  'search.panel': 'Plaatsen zoeken',
  'search.label': 'Zoek een plaats',
  'search.placeholder': 'Brandstof, laden, eten…',
  'search.searching': 'Zoeken…',
  'search.empty': 'Geen plaatsen gevonden.',
  'search.clear': 'Resultaten wissen',

  'tracker.panel': 'Live volgen',
  'tracker.tracking': 'Volgen',
  'tracker.idle': 'Inactief',
  'tracker.start': 'Volgen starten',
  'tracker.stop': 'Volgen stoppen',
  'tracker.startAria': 'Gps-tracking starten',
  'tracker.stopAria': 'Gps-tracking stoppen',
  'tracker.waitingFix': 'Wachten op de eerste gps-fix…',
  'tracker.noAltitude':
    'Deze browser meldt geen hoogte, dus energieschattingen gaan uit van 0 m hoogte.',
  'tracker.liveEnergy': 'Live energieschatting',
  'tracker.onDevice': 'Op apparaat',
  'tracker.updating': 'Bijwerken',
  'tracker.emptyOffline':
    'Offline — wachten op gps-punten en een opgeslagen voertuigprofiel.',
  'tracker.emptyCollecting': 'Gps-punten verzamelen…',
  'tracker.emptyIdle': 'Start het volgen om energie te schatten.',
  'tracker.cachedEstimate': 'Gecachte schatting · bijgewerkt om {time}',
  'tracker.averageSpeed': 'Gemiddelde snelheid',
  'tracker.breakdown':
    'Rolweerstand {rolling} · Luchtweerstand {aero} · Helling {grade} · Hulpverbruik {aux}',
  'tracker.fuelNote': 'Brandstof {value}',

  'vehicle.panel': 'Voertuigprofiel',
  "vehicle.searchLabel": "Voertuigmodel zoeken",
  "vehicle.searchPlaceholder": "Typ een merk of model",
  "vehicle.searchHint": "Kies een model om de technische velden vooraf in te vullen.",
  "vehicle.onboardingTitle": "Stel je voertuig in",
  "vehicle.onboardingLead": "Het voertuig komt eerst. Zoek in de referentiecatalogus of vul de waarden handmatig in; het profiel bepaalt bereik, laden en tol.",
  "vehicle.switch": "Voertuig wisselen",
  "vehicle.add": "Voertuig toevoegen",
  'vehicle.kindLabel': 'Soort voertuig',
  'vehicle.kind.electric': 'Elektrisch',
  'vehicle.kind.combustion': 'Verbranding',
  'vehicle.kind.hybrid': 'Hybride',
  'vehicle.field.battery': 'Bruikbare accu',
  'vehicle.field.referenceConsumption': 'Referentieverbruik',
  'vehicle.field.fuelConsumption': 'Brandstofverbruik',
  'vehicle.field.tank': 'Tankinhoud',
  'vehicle.field.mass': 'Massa',
  'vehicle.field.dragArea': 'Frontaal oppervlak',
  'vehicle.field.soc': 'Laadniveau',
  'vehicle.reload': 'Opnieuw laden',
  'vehicle.reloadAria': 'Voertuigprofiel opnieuw laden van de API',
  'vehicle.save': 'Profiel opslaan',
  'vehicle.saving': 'Opslaan…',
  'vehicle.loadingHint': 'Opgeslagen profiel laden…',
  'vehicle.offlineHint':
    'Offline — wijzigingen worden alleen op dit apparaat opgeslagen.',
  'vehicle.filledHint':
    'Laat velden leeg als ze niet van toepassing zijn op dit voertuig.',
  'vehicle.emptyHint':
    'Nog geen voertuigprofiel opgeslagen. Vul de velden in en sla op.',
  'vehicle.offlineCached':
    'Offline — het op dit apparaat om {time} opgeslagen profiel wordt gebruikt.',
  'vehicle.offlineNoProfile':
    'Offline — op dit apparaat is nog geen voertuigprofiel opgeslagen.',
  'vehicle.apiEmptyCached':
    'De API heeft geen opgeslagen profiel. Het op dit apparaat om {time} opgeslagen profiel wordt getoond. Sla op om het te uploaden.',
  'vehicle.apiUnreachableCached':
    'API niet bereikbaar — het op dit apparaat om {time} opgeslagen profiel wordt gebruikt.',
  'vehicle.savedOnDevice':
    'Op dit apparaat opgeslagen. Maak opnieuw verbinding en sla op om het naar de API te uploaden.',
  'vehicle.saved': 'Voertuigprofiel opgeslagen.',
  'vehicle.savedOfflineAfterError':
    'De API is niet bereikbaar. Alleen op dit apparaat opgeslagen; sla opnieuw op wanneer je online bent om het te uploaden.',
  'vehicle.error.number': 'Voer een geldig getal in.',
  'vehicle.error.negative': 'De waarde mag niet negatief zijn.',
  'vehicle.error.max': 'De waarde mag hoogstens {max} zijn.',
  'vehicle.error.socRange': 'Het laadniveau moet tussen 0 en 100 liggen.',

  'offline.panel': 'Offline en synchronisatie',
  'offline.hazardReports': 'Gevarenmeldingen',
  'offline.nothingWaiting': 'Niets wacht op synchronisatie',
  'offline.waiting': 'Nog {count} in de wachtrij',
  'offline.offlineMap': 'Offlinekaart',
  'offline.moveMap': 'Verplaats de kaart om een gebied te kiezen.',
  'offline.areaEstimate':
    'Huidig gebied: tot {count} tegels (zoom 11–15, max. {max}).',
  'offline.downloadingArea': 'Gebied downloaden…',
  'offline.downloadArea': 'Zichtbaar gebied downloaden',
  'offline.tilesProgress': '{done}/{total} tegels · {size}',
  'offline.storageUsed': 'Gebruikte opslag: {used} van {quota}',
  'offline.routeMap': 'Routekaart',
  'offline.routeMapDescription':
    'Downloadt tegels voor de corridor van de opgeslagen route (zoom 11–15, tot {max} tegels).',
  'offline.downloading': 'Downloaden…',
  'offline.downloadRoute': 'Kaart voor opgeslagen route downloaden',
  'offline.hazardsState': 'Gevaren: {state}',
  'offline.stateNotLoaded': 'Niet geladen',
  'offline.noSyncYet': 'Nog geen meldingen gesynchroniseerd',
  'offline.lastSync': 'Laatste synchronisatie {time}',
  'offline.syncAria':
    'Openstaande gevarenmeldingen nu synchroniseren',
  'offline.syncing': 'Synchroniseren…',
  'offline.syncNow': 'Nu synchroniseren',
  'offline.cachedDescription':
    'Gecachte kaart, gevaren, route en voertuigprofiel.',
  'offline.clearCache': 'Cache wissen',
  'offline.clearCacheAria': 'Gecachte gegevens wissen',
  'offline.pendingKept': 'Openstaande gevarenmeldingen blijven bewaard.',
  'offline.noArea':
    'Verplaats de kaart naar het gebied dat je wilt bewaren.',
  'offline.planRouteFirst': 'Plan en sla eerst een route op.',
  'offline.cacheUnsupported': 'Deze browser biedt geen Cache API.',
  'offline.areaTooLarge': 'Dit gebied is te groot om te cachen.',
  'offline.routeTooShort':
    'Plan een route voordat je de kaart ervan downloadt.',
  'offline.downloadCancelled': 'Download geannuleerd.',
  // Offline library: downloads kept on the device and their removal.
  'offline.library.panel': 'Offlinebibliotheek',
  'offline.library.description': 'Op dit apparaat bewaarde downloads.',
  'offline.library.total': 'Totaal op dit apparaat: {size}',
  'offline.library.empty': 'Nog niets gedownload.',
  'offline.library.emptyHint':
    'Download het zichtbare kaartgebied of de kaart van een opgeslagen route; die verschijnt dan hier.',
  'offline.library.listAria': 'Offline-items op dit apparaat',
  'offline.library.kind.mapArea': 'Kaartgebied',
  'offline.library.kind.route': 'Traject',
  'offline.library.kind.hazards': 'Gevaren',
  'offline.library.kind.traffic': 'Verkeer',
  'offline.library.kind.other': 'Overige',
  'offline.library.tiles': '{count} tegels',
  'offline.library.lastUsed': 'Laatst gebruikt {relative} · {absolute}',
  'offline.library.delete': 'Verwijderen',
  'offline.library.deleteAria': '{label} uit de offlinebibliotheek verwijderen',
  'offline.library.deleteTitle': '{label} verwijderen?',
  'offline.library.deleteIntro': 'Deze items worden van dit apparaat verwijderd:',
  'offline.library.deleteTotal': 'Totaal vrijgemaakt: {size}',
  'offline.library.deleteRoutes': 'Routes die hiervan afhangen worden ook verwijderd:',
  'offline.library.deleteWarnings': 'Waarschuwingen',
  'offline.library.deleteConfirm': 'Verwijderen',
  'offline.library.deleting': 'Verwijderen…',
  'offline.library.closeAria': 'Verwijderbevestiging sluiten',
  'offline.library.planFailed':
    'Kon niet bepalen wat er verwijderd zou worden. Probeer het opnieuw.',
  'offline.library.deleted': 'Van dit apparaat verwijderd · {size} vrijgemaakt',
  'offline.library.mapNear': 'Kaart bij {coordinates}',
  'offline.library.routeTo': 'Route naar {destination}',
  'offline.library.routeCorridor': 'Kaart langs de route naar {destination}',
  'offlineQueue.unavailable': 'IndexedDB is niet beschikbaar in deze browser.',
  'offlineQueue.openFailed':
    'Kon de offline meldingendatabase niet openen.',
  'offlineQueue.blocked':
    'De offline meldingendatabase wordt geblokkeerd door een ander tabblad.',
  'offlineQueue.requestFailed':
    'Een verzoek aan de offline database is mislukt.',
  'offlineQueue.transactionFailed':
    'Een transactie van de offline database is mislukt.',
  'offlineQueue.transactionAborted':
    'Een transactie van de offline database is afgebroken.',

  'route.panel': 'Route',
  'route.origin': 'Vertrek',
  'route.destination': 'Bestemming',
  'route.latitude': 'Breedtegraad',
  'route.longitude': 'Lengtegraad',
  'route.useCurrentLocation': 'Huidige locatie gebruiken',
  'route.useCurrentLocationAria':
    'De laatste gps-fix als routevertrek gebruiken',
  'route.waitingOrigin':
    'Wachten op de eerste gps-fix om het vertrek in te stellen…',
  'route.usingFix': 'De laatste gps-fix van {time} wordt gebruikt.',
  'route.typeOrigin':
    'Voer een vertrek in of start het volgen voor een gps-fix.',
  'route.typeOriginOrFix':
    'Voer een vertrek in of gebruik de laatste gps-fix van {time}.',
  'route.offline':
    'Offline — maak opnieuw verbinding om een nieuwe route te plannen. Het laatst gecachte plan blijft hieronder zichtbaar.',
  'route.plan': 'Route plannen',
  'route.planning': 'Route plannen…',
  'route.planningDetail':
    'De route wordt gepland en daarna worden energie en laadstops geschat…',
  'route.showingCachedSuffix':
    'De gecachte route van {time} wordt getoond.',
  'route.offlineCached':
    'Offline — het op dit apparaat op {time} opgeslagen plan wordt getoond. Energie en laden worden offline niet opnieuw berekend.',
  'route.planned': 'Geplande route',
  'route.clear': 'Route wissen',
  'route.clearAria': 'De geplande route wissen',
  'route.avgSpeed': 'Gem. snelheid',
  'route.lessThanMinute': 'minder dan 1 min',
  'route.energy': 'Route-energie',
  'route.estimateUnavailable':
    'Voor deze route is geen energieschatting beschikbaar.',
  'route.socAfter': 'Accu bij aankomst',
  'route.noAltitude':
    'De routeplanner gaf geen hoogte terug, dus de energieschatting gaat uit van een vlakke weg.',
  'route.socHint':
    'Accu bij aankomst is beschikbaar voor elektrische voertuigen met een opgeslagen accucapaciteit en laadniveau.',
  'route.chargingPlan': 'Laadplan',
  'route.chargingNeedsEstimate':
    'Laadstops hebben een energieschatting van de route nodig.',
  'route.chargingUnavailable':
    'Voor deze route is geen laadplan beschikbaar.',
  'route.chargingNotNeeded':
    'Laden niet nodig — de route valt binnen het huidige bereik.',
  'route.chargingInfeasible':
    'Niet haalbaar met het huidige laadniveau, de reserve en de stations langs deze route.',
  'route.chargeStop': 'Laden {duration} · accu {arrival} → {departure}',
  'route.totalChargeTime': 'Totale laadtijd: {duration}.',
  'route.footer':
    'Route, energie en laden worden berekend door de Pekwaab-API. De offlinemodus toont het laatst gecachte plan met tijdstempel.',
  'route.cachedSaved': 'Gecacht resultaat opgeslagen op {time}',
  'route.liveFetched': 'Actueel resultaat opgehaald om {time}',
  'route.tooShort': 'De route is te kort om de energie te schatten.',
  'route.chargingElectricOnly':
    'Laadplanning is alleen beschikbaar voor elektrische voertuigen.',
  'route.chargingProfile':
    'Sla een voertuigprofiel op om laadstops te plannen.',
  'route.estimateProfile':
    'Sla een voertuigprofiel op om de energie voor deze route te schatten.',
  'route.field.originLat': 'breedtegraad van vertrek',
  'route.field.originLon': 'lengtegraad van vertrek',
  'route.field.destinationLat': 'breedtegraad van bestemming',
  'route.field.destinationLon': 'lengtegraad van bestemming',
  'route.error.required': 'Voer de {field} in.',
  'route.error.number': 'Voer een geldig getal in voor de {field}.',
  'route.error.range': 'De {field} moet tussen {min} en {max} liggen.',

  'unit.wh': 'Wh',
  'unit.kwh': 'kWh',
  'unit.whPerKm': 'Wh/km',
  'unit.liters': 'L',
  'unit.litersPer100Km': 'L/100 km',
  'unit.kg': 'kg',
  'unit.squareMeters': 'm²',
  'unit.percent': '%',

  'app.synced.one': '{count} openstaande gevarenmelding gesynchroniseerd.',
  'app.synced.few': '{count} openstaande gevarenmeldingen gesynchroniseerd.',
  'app.synced.many': '{count} openstaande gevarenmeldingen gesynchroniseerd.',
  'app.synced.other': '{count} openstaande gevarenmeldingen gesynchroniseerd.',
  'hazards.count.one': '{count} gevaar in beeld',
  'hazards.count.few': '{count} gevaren in beeld',
  'hazards.count.many': '{count} gevaren in beeld',
  'hazards.count.other': '{count} gevaren in beeld',
  'offline.failedReports.one':
    '{count} melding is gestopt na {attempts} pogingen. Gebruik Nu synchroniseren om het handmatig opnieuw te proberen.',
  'offline.failedReports.few':
    '{count} meldingen zijn gestopt na {attempts} pogingen. Gebruik Nu synchroniseren om ze handmatig opnieuw te proberen.',
  'offline.failedReports.many':
    '{count} meldingen zijn gestopt na {attempts} pogingen. Gebruik Nu synchroniseren om ze handmatig opnieuw te proberen.',
  'offline.failedReports.other':
    '{count} meldingen zijn gestopt na {attempts} pogingen. Gebruik Nu synchroniseren om ze handmatig opnieuw te proberen.',
  'route.steps': 'Route',
  'route.step.depart': 'Vertrek',
  'route.step.arrive': 'Bestemming bereiken',
  'route.step.continue': 'Ga door',
  'route.step.turn': 'Sla',
  'route.step.merge': 'Voeg in',
  'route.step.fork': 'Houd de splitsing',
  'route.step.roundabout': 'Neem de rotonde',
  'route.step.ramp': 'Neem de oprit',
  'route.step.newName': 'Ga door',
  'route.step.unknown': 'Ga door',
  'route.direction.left': 'links',
  'route.direction.right': 'rechts',
  'route.direction.slightLeft': 'licht links',
  'route.direction.slightRight': 'licht rechts',
  'route.direction.sharpLeft': 'scherp links',
  'route.direction.sharpRight': 'scherp rechts',
  'route.direction.straight': 'rechtdoor',
  'route.direction.uTurn': 'keren',
  'route.step.onto': 'naar {road}',
  'route.step.none': 'Deze route heeft geen afslaginstructies.',
  'alerts.ahead': '{kind} vooruit · {distance}',
  'alerts.mute': 'Gevarenwaarschuwingen dempen',
  'alerts.unmute': 'Gevarenwaarschuwingen aanzetten',
  'alerts.aria': 'Gevarenwaarschuwing',
  'upcoming.title': 'Volgende stops',
  'upcoming.fuel': 'Tanken',
  'upcoming.charging': 'Laden',
  'upcoming.lodging': 'Slapen',
  'upcoming.food': 'Eten',
  'upcoming.restroom': 'Toilet',
  'upcoming.planned': 'Geplande stop',
  'upcoming.empty': 'Geen stops gevonden op deze route.',
  'upcoming.add': '{name} als volgende stop toevoegen',
  'upcoming.added': '{name} is nu je volgende stop.',
  'common.loading': 'Laden…',
  'map.locationUnavailable': 'Locatie niet beschikbaar',
  'map.locationDeniedHelp': 'Locatie is geblokkeerd voor deze site. Open de site-instellingen (slotje) → Locatie → Toestaan en probeer opnieuw.',
  'map.locationWaiting': 'Wachten op gps-signaal…',
  'map.locationAria': 'Mijn locatie tonen of uitleggen waarom die niet beschikbaar is',
  'map.tryAgain': 'Opnieuw proberen',
  'map.close': 'Sluiten',
  'p2p.peers': '{count} bestuurders in de buurt',
  'p2p.aria': 'Voertuignetwerk',
  'bookmarks.title': 'Opgeslagen plaatsen',
  'bookmarks.save': 'Huidige locatie opslaan',
  'bookmarks.empty': 'Nog geen opgeslagen plaatsen.',
  'bookmarks.delete': '{name} verwijderen',
  'bookmarks.saved': '{name} opgeslagen.',
  'bookmarks.needFix': 'Wachten op gps-signaal om deze locatie op te slaan.',
  'bookmarks.syncError': 'Lokaal opgeslagen; synchroniseert zodra je online bent.',
  'bookmarks.defaultName': 'Opgeslagen plaats',
} satisfies LocaleMessages;

export default nl;
