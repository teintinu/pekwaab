import type { LocaleMessages } from './en';

const de = {
  'app.description':
    'Energiebewusstes Fahrten-Tracking, Fahrzeugprofile und Gefahrenmeldungen der Community.',
  'app.tagline': 'Fahrbegleiter',
  'app.pendingBadge': '{count} ausstehend',
  'app.pendingAria': 'Gefahrenmeldungen warten auf Synchronisierung: {count}',
  'app.mapCredit': 'Kartendaten © OpenStreetMap-Mitwirkende.',
  'app.footerVersion':
    'Pekwaab v{version} · Der Offline-Modus zeigt zwischengespeicherte Daten mit Zeitstempel.',
  'app.cacheCleared':
    'Zwischengespeicherte Daten gelöscht. Ausstehende Gefahrenmeldungen wurden behalten.',
  'app.cacheClearFailed':
    'Nicht alle zwischengespeicherten Daten konnten gelöscht werden.',
  'app.hazardConfirmed': 'Danke — Gefahr bestätigt.',
  'app.hazardDenied': 'Danke — Gefahr als nicht mehr vorhanden markiert.',
  'app.hazardQueuedOffline':
    'Offline — Gefahr auf diesem Gerät gespeichert und zur Synchronisierung eingereiht.',
  'app.hazardReported':
    'Gefahr gemeldet. Danke, dass du anderen Fahrern hilfst.',
  'app.hazardQueuedApi':
    'Die API ist nicht erreichbar — Gefahr zur Synchronisierung eingereiht.',

  'common.language': 'Sprache',
  'common.online': 'Verbunden',
  'common.offline': 'Ohne Verbindung',
  'common.live': 'Aktuell',
  'common.cached': 'Cache',
  'common.cancel': 'Abbrechen',
  'common.distance': 'Entfernung',
  'common.duration': 'Dauer',
  'common.speed': 'Geschwindigkeit',
  'common.altitude': 'Höhe',
  'common.accuracy': 'Genauigkeit',
  'common.elevationGain': 'Höhengewinn',
  'toast.dismiss': 'Benachrichtigung schließen',

  'error.cancelled': 'Die Anfrage wurde abgebrochen.',
  'error.network':
    'Die Pekwaab-API ist nicht erreichbar. Prüfe, ob der Server läuft.',
  'error.requestFailed': 'Die Anfrage ist mit Status {status} fehlgeschlagen.',
  'error.invalidResponse': 'Die API hat eine ungültige Antwort zurückgegeben.',
  'error.generic': 'Etwas ist schiefgelaufen. Bitte versuche es erneut.',

  'geo.denied':
    'Der Standortzugriff wurde verweigert. Erlaube den Standortzugriff und versuche es erneut.',
  'geo.unavailable':
    'Dein Standort ist derzeit nicht verfügbar. Gehe an einen offenen Ort und versuche es erneut.',
  'geo.timeout':
    'Zeitüberschreitung beim Warten auf einen GPS-Fix. Wir versuchen es weiter…',
  'geo.unsupported': 'Dieser Browser unterstützt keine Geolokalisierung.',
  'geo.startFailed':
    'Das GPS-Tracking konnte in diesem Browser nicht gestartet werden.',
  'geo.readFailed': 'Dein Standort konnte nicht gelesen werden.',

  'hazard.kind.accident': 'Unfall',
  'hazard.kind.hazard': 'Gefahr',
  'hazard.kind.pothole': 'Schlagloch',
  'hazard.kind.road_closure': 'Straßensperrung',
  'hazard.kind.construction': 'Baustelle',
  'hazard.kind.stopped_vehicle': 'Stehendes Fahrzeug',
  'hazard.kind.flooding': 'Überschwemmung',
  'hazard.kind.debris': 'Trümmer',
  'hazard.kind.animal': 'Tier',
  'hazards.loading': 'Gefahren werden geladen…',
  'hazards.unavailable': 'Gefahren nicht verfügbar',
  'hazards.none': 'Keine Gefahren in der Ansicht',
  'hazards.cachedAt': 'Zwischengespeichert um {time}',
  'hazards.updatedAt': 'Aktualisiert um {time}',
  'hazards.retryAria': 'Gefahren erneut laden',
  'hazards.offlineNoCache':
    'Du bist offline und für diesen Bereich sind noch keine Gefahren zwischengespeichert.',
  'hazardReport.title': 'Gefahr melden',
  'hazardReport.closeAria': 'Gefahrenmelde-Panel schließen',
  'hazardReport.kind': 'Art der Gefahr',
  'hazardReport.send': 'Meldung senden',
  'hazardReport.sending': 'Wird gesendet…',
  'hazardPopup.meta': '{time} · {confidence} Vertrauen',
  'hazardPopup.votes': '{still} noch da · {denied} nicht mehr da',
  'hazardPopup.stillThere': 'Noch da',
  'hazardPopup.notThere': 'Nicht mehr da',
  'hazardPopup.confirmAria':
    'Bestätigen, dass diese Gefahr ({kind}) noch da ist',
  'hazardPopup.denyAria':
    'Melden, dass diese Gefahr ({kind}) nicht mehr da ist',

  'map.ariaLabel': 'Karte deiner Fahrt und der gemeldeten Gefahren',
  'map.attribution': 'Mitwirkende',
  'map.hazardMarker': 'Gefahr: {kind}',
  'map.recenter': 'Auf meine Position zentrieren',
  'map.recenterAria': 'Karte auf meine Position zentrieren',
  'map.zoomIn': 'Vergrößern',
  'map.zoomOut': 'Verkleinern',
  'map.closePopup': 'Fenster schließen',
  'traffic.kind.jam': 'Stau',
  'traffic.kind.weather': 'Wetter',
  'traffic.offlineNoCache':
    'Offline und kein Verkehr für diesen Bereich zwischengespeichert.',

  'search.panel': 'Orte suchen',
  'search.label': 'Ort suchen',
  'search.placeholder': 'Tanken, Laden, Essen…',
  'search.searching': 'Suche läuft…',
  'search.empty': 'Keine Orte gefunden.',
  'search.clear': 'Ergebnisse löschen',

  'tracker.panel': 'Live-Aufzeichnung',
  'tracker.tracking': 'Aufzeichnung aktiv',
  'tracker.idle': 'Inaktiv',
  'tracker.start': 'Aufzeichnung starten',
  'tracker.stop': 'Aufzeichnung stoppen',
  'tracker.startAria': 'GPS-Aufzeichnung starten',
  'tracker.stopAria': 'GPS-Aufzeichnung stoppen',
  'tracker.waitingFix': 'Warten auf den ersten GPS-Fix…',
  'tracker.noAltitude':
    'Dieser Browser meldet keine Höhe, daher rechnen die Energieschätzungen mit 0 m Höhe.',
  'tracker.liveEnergy': 'Live-Energieschätzung',
  'tracker.onDevice': 'Auf dem Gerät',
  'tracker.updating': 'Wird aktualisiert',
  'tracker.emptyOffline':
    'Offline — warten auf GPS-Punkte und ein gespeichertes Fahrzeugprofil.',
  'tracker.emptyCollecting': 'GPS-Punkte werden gesammelt…',
  'tracker.emptyIdle':
    'Starte die Aufzeichnung, um die Energie zu schätzen.',
  'tracker.cachedEstimate':
    'Zwischengespeicherte Schätzung · aktualisiert um {time}',
  'tracker.averageSpeed': 'Durchschnittsgeschwindigkeit',
  'tracker.breakdown':
    'Rollwiderstand {rolling} · Luftwiderstand {aero} · Steigung {grade} · Nebenverbraucher {aux}',
  'tracker.fuelNote': 'Kraftstoff {value}',

  "hud.settings": "Anzeigen",
  "hud.details": "Details",
  "hud.hideDetails": "Details ausblenden",
  "hud.next": "Nächste",
  "hud.noRoute": "Plane eine Route, um das nächste Manöver zu sehen",
  "hud.eta": "Ankunft",
  "hud.time": "Uhrzeit",
  "hud.start": "Start",
  "hud.stop": "Stopp",
  "hud.driving": "Fahren",
  "vehicle.energySources": "Energiequellen",
  "energy.electric": "Elektrisch",
  "energy.gasoline": "Benzin",
  "energy.ethanol": "Ethanol",
  "energy.diesel": "Diesel",
  "energy.cng": "CNG",
  "vehicle.field.connector": "Anschluss",
  "vehicle.field.maxChargePower": "Maximale Ladeleistung",
  "vehicle.field.batteryCurrent": "Aktueller Batteriestand",
  "vehicle.field.tankPercent": "Aktueller Tankstand",
  "vehicle.energyRequired": "Wähle mindestens eine Energiequelle.",
  'vehicle.panel': 'Fahrzeugprofil',
  "vehicle.searchLabel": "Fahrzeugmodell suchen",
  "vehicle.searchPlaceholder": "Marke oder Modell eingeben",
  "vehicle.searchHint": "Wähle ein Modell, um die technischen Felder vorzufüllen.",
  "vehicle.onboardingTitle": "Fahrzeug einrichten",
  "vehicle.onboardingLead": "Das Fahrzeug kommt zuerst. Suche im Referenzkatalog oder gib die Werte manuell ein; das Profil bestimmt Reichweite, Laden und Maut.",
  "vehicle.switch": "Fahrzeug wechseln",
  "vehicle.add": "Fahrzeug hinzufügen",
  'vehicle.kindLabel': 'Fahrzeugtyp',
  'vehicle.kind.electric': 'Elektrisch',
  'vehicle.kind.combustion': 'Verbrenner',
  'vehicle.kind.hybrid': 'Hybrid',
  'vehicle.field.battery': 'Nutzbare Batterie',
  'vehicle.field.referenceConsumption': 'Referenzverbrauch',
  'vehicle.field.fuelConsumption': 'Kraftstoffverbrauch',
  'vehicle.field.tank': 'Tankvolumen',
  'vehicle.field.mass': 'Masse',
  'vehicle.field.dragArea': 'Stirnfläche',
  'vehicle.field.soc': 'Ladezustand',
  'vehicle.defaultLabel': 'Mein Fahrzeug',
  'vehicle.reload': 'Neu laden',
  'vehicle.reloadAria': 'Fahrzeugprofil von der API neu laden',
  'vehicle.save': 'Profil speichern',
  'vehicle.saving': 'Wird gespeichert…',
  'vehicle.loadingHint': 'Gespeichertes Profil wird geladen…',
  'vehicle.offlineHint':
    'Offline — Änderungen werden nur auf diesem Gerät gespeichert.',
  'vehicle.filledHint':
    'Lass Felder leer, wenn sie für dieses Fahrzeug nicht gelten.',
  'vehicle.emptyHint':
    'Noch kein Fahrzeugprofil gespeichert. Fülle die Felder aus und speichere.',
  'vehicle.offlineCached':
    'Offline — das auf diesem Gerät um {time} gespeicherte Profil wird verwendet.',
  'vehicle.offlineNoProfile':
    'Offline — auf diesem Gerät ist noch kein Fahrzeugprofil gespeichert.',
  'vehicle.apiEmptyCached':
    'Die API hat kein gespeichertes Profil. Das auf diesem Gerät um {time} gespeicherte Profil wird angezeigt. Speichere, um es hochzuladen.',
  'vehicle.apiUnreachableCached':
    'API nicht erreichbar — das auf diesem Gerät um {time} gespeicherte Profil wird verwendet.',
  'vehicle.savedOnDevice':
    'Auf diesem Gerät gespeichert. Stelle die Verbindung wieder her und speichere erneut, um es in die API hochzuladen.',
  'vehicle.saved': 'Fahrzeugprofil gespeichert.',
  'vehicle.savedOfflineAfterError':
    'Die API ist nicht erreichbar. Nur auf diesem Gerät gespeichert; speichere erneut, wenn du online bist, um es hochzuladen.',
  'vehicle.error.number': 'Gib eine gültige Zahl ein.',
  'vehicle.error.negative': 'Der Wert darf nicht negativ sein.',
  'vehicle.error.max': 'Der Wert darf höchstens {max} sein.',
  'vehicle.error.socRange':
    'Der Ladezustand muss zwischen 0 und 100 liegen.',

  'offline.panel': 'Offline und Synchronisierung',
  'offline.hazardReports': 'Gefahrenmeldungen',
  'offline.nothingWaiting': 'Nichts wartet auf Synchronisierung',
  'offline.waiting': 'Noch {count} in der Warteschlange',
  'offline.offlineMap': 'Offline-Karte',
  'offline.moveMap': 'Verschiebe die Karte, um einen Bereich auszuwählen.',
  'offline.areaEstimate':
    'Aktueller Bereich: bis zu {count} Kacheln (Zoomstufen 11–15, max. {max}).',
  'offline.downloadingArea': 'Bereich wird heruntergeladen…',
  'offline.downloadArea': 'Sichtbaren Bereich herunterladen',
  'offline.tilesProgress': '{done}/{total} Kacheln · {size}',
  'offline.storageUsed': 'Belegter Speicher: {used} von {quota}',
  'offline.routeMap': 'Routenkarte',
  'offline.routeMapDescription':
    'Lädt Kacheln für den Korridor der gespeicherten Route (Zoomstufen 11–15, bis zu {max} Kacheln).',
  'offline.downloading': 'Wird heruntergeladen…',
  'offline.downloadRoute': 'Karte für gespeicherte Route herunterladen',
  'offline.hazardsState': 'Gefahren: {state}',
  'offline.stateNotLoaded': 'Nicht geladen',
  'offline.noSyncYet': 'Noch keine Meldungen synchronisiert',
  'offline.lastSync': 'Letzte Synchronisierung {time}',
  'offline.syncAria':
    'Ausstehende Gefahrenmeldungen jetzt synchronisieren',
  'offline.syncing': 'Wird synchronisiert…',
  'offline.syncNow': 'Jetzt synchronisieren',
  'offline.cachedDescription':
    'Zwischengespeicherte Karte, Gefahren, Route und Fahrzeugprofil.',
  'offline.clearCache': 'Cache leeren',
  'offline.clearCacheAria': 'Zwischengespeicherte Daten löschen',
  'offline.pendingKept': 'Ausstehende Gefahrenmeldungen bleiben erhalten.',
  'offline.noArea':
    'Verschiebe die Karte auf den Bereich, den du behalten möchtest.',
  'offline.planRouteFirst': 'Plane und speichere zuerst eine Route.',
  'offline.cacheUnsupported':
    'Dieser Browser stellt die Cache-API nicht bereit.',
  'offline.areaTooLarge': 'Dieser Bereich ist zu groß zum Zwischenspeichern.',
  'offline.routeTooShort':
    'Plane eine Route, bevor du ihre Karte herunterlädst.',
  'offline.downloadCancelled': 'Download abgebrochen.',
  // Offline library: downloads kept on the device and their removal.
  'offline.library.panel': 'Offline-Bibliothek',
  'offline.library.description': 'Auf diesem Gerät gespeicherte Downloads.',
  'offline.library.total': 'Insgesamt auf dem Gerät: {size}',
  'offline.library.empty': 'Noch nichts heruntergeladen.',
  'offline.library.emptyHint':
    'Lade den sichtbaren Kartenbereich oder die Karte einer gespeicherten Strecke herunter; sie erscheint dann hier.',
  'offline.library.listAria': 'Offline-Inhalte auf diesem Gerät',
  'offline.library.kind.mapArea': 'Kartenbereich',
  'offline.library.kind.route': 'Strecke',
  'offline.library.kind.hazards': 'Gefahren',
  'offline.library.kind.traffic': 'Verkehr',
  'offline.library.kind.other': 'Sonstiges',
  'offline.library.tiles': '{count} Kacheln',
  'offline.library.lastUsed': 'Zuletzt verwendet {relative} · {absolute}',
  'offline.library.delete': 'Löschen',
  'offline.library.deleteAria': '{label} aus der Offline-Bibliothek löschen',
  'offline.library.deleteTitle': '{label} löschen?',
  'offline.library.deleteIntro': 'Diese Elemente werden von diesem Gerät entfernt:',
  'offline.library.deleteTotal': 'Insgesamt freigegeben: {size}',
  'offline.library.deleteRoutes': 'Davon abhängige Strecken werden ebenfalls entfernt:',
  'offline.library.deleteWarnings': 'Hinweise',
  'offline.library.deleteConfirm': 'Löschen',
  'offline.library.deleting': 'Wird gelöscht…',
  'offline.library.closeAria': 'Löschbestätigung schließen',
  'offline.library.planFailed':
    'Es konnte nicht ermittelt werden, was entfernt würde. Versuche es erneut.',
  'offline.library.deleted': 'Von diesem Gerät entfernt · {size} freigegeben',
  'offline.library.mapNear': 'Karte bei {coordinates}',
  'offline.library.routeTo': 'Route nach {destination}',
  'offline.library.routeCorridor': 'Karte entlang der Route nach {destination}',
  'offlineQueue.unavailable':
    'IndexedDB ist in diesem Browser nicht verfügbar.',
  'offlineQueue.openFailed':
    'Die Offline-Meldungsdatenbank konnte nicht geöffnet werden.',
  'offlineQueue.blocked':
    'Die Offline-Meldungsdatenbank wird von einem anderen Tab blockiert.',
  'offlineQueue.requestFailed':
    'Eine Anfrage an die Offline-Datenbank ist fehlgeschlagen.',
  'offlineQueue.transactionFailed':
    'Eine Transaktion der Offline-Datenbank ist fehlgeschlagen.',
  'offlineQueue.transactionAborted':
    'Eine Transaktion der Offline-Datenbank wurde abgebrochen.',

  'route.panel': 'Route',
  "route.originPlaceholder": "Start",
  "route.destinationPlaceholder": "Ziel eingeben",
  "route.options": "Routenoptionen",
  "route.avoidHighways": "Autobahnen vermeiden",
  "route.avoidTolls": "Maut vermeiden",
  "route.avoidFerries": "Fähren vermeiden",
  "route.avoidUnpaved": "Unbefestigte Straßen vermeiden",
  "route.inDevelopment": "In Entwicklung",
  'route.currentLocation': 'Aktueller Standort',
  'route.origin': 'Start',
  'route.destination': 'Ziel',
  'route.latitude': 'Breitengrad',
  'route.longitude': 'Längengrad',
  'route.useCurrentLocation': 'Aktuellen Standort verwenden',
  'route.useCurrentLocationAria':
    'Den letzten GPS-Fix als Routenstart verwenden',
  'route.waitingOrigin':
    'Warten auf den ersten GPS-Fix, um den Start festzulegen…',
  'route.usingFix': 'Der letzte GPS-Fix von {time} wird verwendet.',
  'route.typeOrigin':
    'Gib einen Start ein oder starte die Aufzeichnung für einen GPS-Fix.',
  'route.typeOriginOrFix':
    'Gib einen Start ein oder verwende den letzten GPS-Fix von {time}.',
  'route.offline':
    'Offline — stelle die Verbindung wieder her, um eine neue Route zu planen. Der letzte gespeicherte Plan bleibt unten sichtbar.',
  'route.plan': 'Route planen',
  'route.planning': 'Route wird geplant…',
  'route.planningDetail':
    'Route wird geplant, danach Energie und Ladestopps geschätzt…',
  'route.showingCachedSuffix':
    'Die zwischengespeicherte Route von {time} wird angezeigt.',
  'route.offlineCached':
    'Offline — der auf diesem Gerät am {time} gespeicherte Plan wird angezeigt. Energie und Laden werden offline nicht neu berechnet.',
  'route.planned': 'Geplante Route',
  'route.clear': 'Route löschen',
  'route.clearAria': 'Die geplante Route löschen',
  'route.avgSpeed': 'Ø Geschwindigkeit',
  'route.lessThanMinute': '< 1 Min.',
  'route.energy': 'Routenenergie',
  'route.estimateUnavailable':
    'Für diese Route ist keine Energieschätzung verfügbar.',
  'route.socAfter': 'Batterie bei Ankunft',
  'route.noAltitude':
    'Der Router hat keine Höhe geliefert, daher nimmt die Energieschätzung eine flache Straße an.',
  'route.socHint':
    'Batterie bei Ankunft ist für Elektrofahrzeuge mit gespeicherter Batteriekapazität und Ladezustand verfügbar.',
  'route.chargingPlan': 'Ladeplan',
  'route.chargingNeedsEstimate':
    'Ladestopps benötigen eine Energieschätzung der Route.',
  'route.chargingUnavailable':
    'Für diese Route ist kein Ladeplan verfügbar.',
  'route.chargingNotNeeded':
    'Kein Laden nötig — die Route liegt innerhalb der aktuellen Reichweite.',
  "route.tolls": "Maut",
  "route.tollPlazas": "Mautstellen",
  "route.tollUnknown": "zu bestätigen",
  "route.tollUnknownHint": "Preis zu bestätigen",
  'route.chargingInfeasible':
    'Mit dem aktuellen Ladezustand, der Reserve und den Stationen entlang dieser Route nicht machbar.',
  'route.chargeStop': 'Laden {duration} · Batterie {arrival} → {departure}',
  'route.totalChargeTime': 'Gesamte Ladezeit: {duration}',
  'route.footer':
    'Route, Energie und Laden werden von der Pekwaab-API berechnet. Der Offline-Modus zeigt den letzten gespeicherten Plan mit Zeitstempel.',
  'route.cachedSaved':
    'Zwischengespeichertes Ergebnis: {time}',
  'route.liveFetched': 'Aktuelles Ergebnis abgerufen um {time}',
  'route.tooShort':
    'Die Route ist zu kurz, um die Energie zu schätzen.',
  'route.chargingElectricOnly':
    'Die Ladeplanung ist nur für Elektrofahrzeuge verfügbar.',
  'route.chargingProfile':
    'Speichere ein Fahrzeugprofil, um Ladestopps zu planen.',
  'route.estimateProfile':
    'Speichere ein Fahrzeugprofil, um die Energie für diese Route zu schätzen.',
  'route.field.originLat': 'Breitengrad des Starts',
  'route.field.originLon': 'Längengrad des Starts',
  'route.field.destinationLat': 'Breitengrad des Ziels',
  'route.field.destinationLon': 'Längengrad des Ziels',
  'route.error.required': 'Gib den {field} ein.',
  'route.error.number': 'Gib eine gültige Zahl für den {field} ein.',
  'route.error.range': 'Der {field} muss zwischen {min} und {max} liegen.',

  'unit.wh': 'Wh',
  'unit.kwh': 'kWh',
  'unit.whPerKm': 'Wh/km',
  'unit.liters': 'L',
  'unit.litersPer100Km': 'L/100 km',
  'unit.kg': 'kg',
  'unit.squareMeters': 'm²',
  'unit.percent': '%',

  'app.synced.one': '{count} ausstehende Gefahrenmeldung synchronisiert.',
  'app.synced.few': '{count} ausstehende Gefahrenmeldungen synchronisiert.',
  'app.synced.many': '{count} ausstehende Gefahrenmeldungen synchronisiert.',
  'app.synced.other': '{count} ausstehende Gefahrenmeldungen synchronisiert.',
  'hazards.count.one': '{count} Gefahr in der Ansicht',
  'hazards.count.few': '{count} Gefahren in der Ansicht',
  'hazards.count.many': '{count} Gefahren in der Ansicht',
  'hazards.count.other': '{count} Gefahren in der Ansicht',
  'offline.failedReports.one':
    '{count} Meldung wurde nach {attempts} Versuchen gestoppt. Nutze „Jetzt synchronisieren“, um es manuell erneut zu versuchen.',
  'offline.failedReports.few':
    '{count} Meldungen wurden nach {attempts} Versuchen gestoppt. Nutze „Jetzt synchronisieren“, um sie manuell erneut zu versuchen.',
  'offline.failedReports.many':
    '{count} Meldungen wurden nach {attempts} Versuchen gestoppt. Nutze „Jetzt synchronisieren“, um sie manuell erneut zu versuchen.',
  'offline.failedReports.other':
    '{count} Meldungen wurden nach {attempts} Versuchen gestoppt. Nutze „Jetzt synchronisieren“, um sie manuell erneut zu versuchen.',
  'route.steps': 'Route',
  'route.step.depart': 'Abfahrt',
  'route.step.arrive': 'Ziel erreichen',
  'route.step.continue': 'Weiter',
  'route.step.turn': 'Biegen Sie',
  'route.step.merge': 'Einfädeln',
  'route.step.fork': 'An der Gabelung halten',
  'route.step.roundabout': 'Kreisverkehr nehmen',
  'route.step.ramp': 'Auffahrt nehmen',
  'route.step.newName': 'Weiter',
  'route.step.unknown': 'Weiter',
  'route.direction.left': 'links',
  'route.direction.right': 'rechts',
  'route.direction.slightLeft': 'leicht links',
  'route.direction.slightRight': 'leicht rechts',
  'route.direction.sharpLeft': 'scharf links',
  'route.direction.sharpRight': 'scharf rechts',
  'route.direction.straight': 'geradeaus',
  'route.direction.uTurn': 'Wenden',
  'route.step.onto': 'auf {road}',
  'route.step.none': 'Diese Route hat keine Abbiegehinweise.',
  'alerts.ahead': '{kind} voraus · {distance}',
  'alerts.mute': 'Gefahrenwarnungen stumm schalten',
  'alerts.unmute': 'Gefahrenwarnungen einschalten',
  'alerts.aria': 'Gefahrenwarnung',
  'upcoming.title': 'Nächste Stopps',
  'upcoming.fuel': 'Tanken',
  'upcoming.charging': 'Laden',
  'upcoming.lodging': 'Schlafen',
  'upcoming.food': 'Essen',
  'upcoming.restroom': 'Toilette',
  'upcoming.planned': 'Geplanter Stopp',
  'upcoming.empty': 'Keine Stopps auf dieser Route gefunden.',
  'upcoming.add': '{name} als nächsten Stopp hinzufügen',
  'upcoming.added': '{name} ist jetzt Ihr nächster Stopp.',
  'common.loading': 'Wird geladen…',
  'map.locationUnavailable': 'Standort nicht verfügbar',
  'map.locationDeniedHelp': 'Der Standort ist für diese Website blockiert. Öffnen Sie die Website-Einstellungen (Schloss-Symbol) → Standort → Zulassen und versuchen Sie es erneut.',
  'map.locationWaiting': 'Warte auf GPS-Signal…',
  'map.locationAria': 'Meinen Standort anzeigen oder erklären, warum er nicht verfügbar ist',
  'map.tryAgain': 'Erneut versuchen',
  'map.close': 'Schließen',
  'p2p.peers': '{count} Fahrer in der Nähe',
  'p2p.aria': 'Fahrzeugnetzwerk',
  'bookmarks.title': 'Gespeicherte Orte',
  'bookmarks.save': 'Aktuellen Standort speichern',
  'bookmarks.empty': 'Noch keine gespeicherten Orte.',
  'bookmarks.delete': '{name} löschen',
  'bookmarks.saved': '{name} gespeichert.',
  'bookmarks.needFix': 'Warte auf GPS-Signal, um diesen Ort zu speichern.',
  'bookmarks.syncError': 'Lokal gespeichert; Synchronisierung bei Verbindung.',
  'bookmarks.defaultName': 'Gespeicherter Ort',
} satisfies LocaleMessages;

export default de;

