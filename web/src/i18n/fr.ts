import type { LocaleMessages } from './en';

const fr = {
  'app.description':
    'Suivi de trajet économe en énergie, profils de véhicule et dangers routiers signalés par la communauté.',
  'app.tagline': 'Compagnon de conduite',
  'app.pendingBadge': '{count} en attente',
  'app.pendingAria': 'Signalements de danger en attente de synchronisation : {count}',
  'app.mapCredit': 'Données cartographiques © contributeurs OpenStreetMap.',
  'app.footerVersion':
    'Pekwaab v{version} · Le mode hors ligne affiche les données en cache avec leur horodatage.',
  'app.cacheCleared':
    'Données en cache effacées. Les signalements de danger en attente ont été conservés.',
  'app.cacheClearFailed': 'Impossible d’effacer toutes les données en cache.',
  'app.hazardConfirmed': 'Merci — danger confirmé.',
  'app.hazardDenied': 'Merci — danger marqué comme absent.',
  'app.hazardQueuedOffline':
    'Hors ligne — danger enregistré sur cet appareil et mis en file de synchronisation.',
  'app.hazardReported':
    'Danger signalé. Merci d’aider les autres conducteurs.',
  'app.hazardQueuedApi':
    'L’API est inaccessible — danger mis en file de synchronisation.',

  'common.language': 'Langue',
  'common.online': 'En ligne',
  'common.offline': 'Hors ligne',
  'common.live': 'En direct',
  'common.cached': 'En cache',
  'common.cancel': 'Annuler',
  'common.distance': 'Distance',
  'common.duration': 'Durée',
  'common.speed': 'Vitesse',
  'common.altitude': 'Altitude',
  'common.accuracy': 'Précision',
  'common.elevationGain': 'Dénivelé positif',
  'toast.dismiss': 'Fermer la notification',

  'error.cancelled': 'La requête a été annulée.',
  'error.network':
    'Impossible de joindre l’API Pekwaab. Vérifiez que le serveur est démarré.',
  'error.requestFailed': 'La requête a échoué avec le statut {status}.',
  'error.invalidResponse': 'L’API a renvoyé une réponse invalide.',
  'error.generic': 'Une erreur est survenue. Veuillez réessayer.',

  'geo.denied':
    'L’autorisation de localisation a été refusée. Autorisez l’accès à la localisation et réessayez.',
  'geo.unavailable':
    'Votre position est actuellement indisponible. Rendez-vous dans un endroit dégagé et réessayez.',
  'geo.timeout': 'Délai dépassé en attendant une position GPS. Nouvelle tentative…',
  'geo.unsupported': 'Ce navigateur ne prend pas en charge la géolocalisation.',
  'geo.startFailed': 'Impossible de démarrer le suivi GPS dans ce navigateur.',
  'geo.readFailed': 'Impossible de lire votre position.',

  'hazard.kind.accident': 'Accident',
  'hazard.kind.hazard': 'Danger',
  'hazard.kind.pothole': 'Nid-de-poule',
  'hazard.kind.road_closure': 'Route fermée',
  'hazard.kind.construction': 'Travaux',
  'hazard.kind.stopped_vehicle': 'Véhicule arrêté',
  'hazard.kind.flooding': 'Inondation',
  'hazard.kind.debris': 'Débris',
  'hazard.kind.animal': 'Animal',
  'hazards.loading': 'Chargement des dangers…',
  'hazards.unavailable': 'Dangers indisponibles',
  'hazards.none': 'Aucun danger visible',
  'hazards.cachedAt': 'En cache {time}',
  'hazards.updatedAt': 'Mis à jour {time}',
  'hazards.retryAria': 'Réessayer de charger les dangers',
  'hazards.offlineNoCache':
    'Vous êtes hors ligne et aucun danger n’est encore en cache pour cette zone.',
  'hazardReport.title': 'Signaler un danger',
  'hazardReport.closeAria': 'Fermer le panneau de signalement de danger',
  'hazardReport.kind': 'Type de danger',
  'hazardReport.send': 'Envoyer le signalement',
  'hazardReport.sending': 'Envoi…',
  'hazardPopup.meta': '{time} · {confidence} de confiance',
  'hazardPopup.votes': '{still} toujours là · {denied} plus là',
  'hazardPopup.stillThere': 'Toujours là',
  'hazardPopup.notThere': 'Plus là',
  'hazardPopup.confirmAria': 'Confirmer que « {kind} » est toujours là',
  'hazardPopup.denyAria': 'Signaler que « {kind} » n’est plus là',

  'map.ariaLabel':
    'Carte de votre trajet et des dangers routiers signalés',
  'map.attribution': 'contributeurs',
  'map.hazardMarker': 'Danger : {kind}',
  'map.recenter': 'Recentrer sur ma position',
  'map.recenterAria': 'Recentrer la carte sur ma position',
  'map.zoomIn': 'Zoom avant',
  'map.zoomOut': 'Zoom arrière',
  'map.closePopup': 'Fermer la fenêtre',
  'traffic.kind.jam': 'Embouteillage',
  'traffic.kind.weather': 'Météo',
  'traffic.offlineNoCache':
    'Hors ligne et aucune circulation en cache pour cette zone.',

  'search.panel': 'Rechercher des lieux',
  'search.label': 'Rechercher un lieu',
  'search.placeholder': 'Carburant, recharge, restauration…',
  'search.searching': 'Recherche…',
  'search.empty': 'Aucun lieu trouvé.',
  'search.clear': 'Effacer les résultats',

  'tracker.panel': 'Suivi en direct',
  'tracker.tracking': 'Suivi actif',
  'tracker.idle': 'Inactif',
  'tracker.start': 'Démarrer le suivi',
  'tracker.stop': 'Arrêter le suivi',
  'tracker.startAria': 'Démarrer le suivi GPS',
  'tracker.stopAria': 'Arrêter le suivi GPS',
  'tracker.waitingFix': 'En attente du premier signal GPS…',
  'tracker.noAltitude':
    'Ce navigateur ne fournit pas l’altitude ; les estimations d’énergie considèrent donc une altitude de 0 m.',
  'tracker.liveEnergy': 'Estimation d’énergie en direct',
  'tracker.onDevice': 'Sur l’appareil',
  'tracker.updating': 'Mise à jour',
  'tracker.emptyOffline':
    'Hors ligne — en attente de points GPS et d’un profil de véhicule enregistré.',
  'tracker.emptyCollecting': 'Collecte des points GPS…',
  'tracker.emptyIdle': 'Démarrez le suivi pour estimer l’énergie.',
  'tracker.cachedEstimate': 'Estimation en cache · mise à jour {time}',
  'tracker.averageSpeed': 'Vitesse moyenne',
  'tracker.breakdown':
    'Roulement {rolling} · Aérodynamique {aero} · Pente {grade} · Auxiliaires {aux}',
  'tracker.fuelNote': 'Carburant {value}',

  'vehicle.panel': 'Profil du véhicule',
  "vehicle.searchLabel": "Rechercher un modèle",
  "vehicle.searchPlaceholder": "Saisissez la marque ou le modèle",
  "vehicle.searchHint": "Choisissez un modèle pour préremplir les données techniques.",
  "vehicle.onboardingTitle": "Configurez votre véhicule",
  'vehicle.onboardingLead': "Le véhicule passe avant tout. Cherchez dans le catalogue de référence ou saisissez les valeurs ; le profil détermine l'autonomie, la recharge et les péages.",
  "vehicle.switch": "Changer de véhicule",
  "vehicle.add": "Ajouter un véhicule",
  'vehicle.kindLabel': 'Type de véhicule',
  'vehicle.kind.electric': 'Électrique',
  'vehicle.kind.combustion': 'Thermique',
  'vehicle.kind.hybrid': 'Hybride',
  'vehicle.field.battery': 'Batterie utilisable',
  'vehicle.field.referenceConsumption': 'Consommation de référence',
  'vehicle.field.fuelConsumption': 'Consommation de carburant',
  'vehicle.field.tank': 'Capacité du réservoir',
  'vehicle.field.mass': 'Masse',
  'vehicle.field.dragArea': 'Surface de traînée',
  'vehicle.field.soc': 'Niveau de charge',
  'vehicle.reload': 'Recharger',
  'vehicle.reloadAria': 'Recharger le profil du véhicule depuis l’API',
  'vehicle.save': 'Enregistrer le profil',
  'vehicle.saving': 'Enregistrement…',
  'vehicle.loadingHint': 'Chargement du profil enregistré…',
  'vehicle.offlineHint':
    'Hors ligne — les modifications sont enregistrées uniquement sur cet appareil.',
  'vehicle.filledHint':
    'Laissez vides les champs qui ne s’appliquent pas à ce véhicule.',
  'vehicle.emptyHint':
    'Aucun profil de véhicule enregistré. Remplissez les champs et enregistrez.',
  'vehicle.offlineCached':
    'Hors ligne — utilisation du profil enregistré sur cet appareil à {time}.',
  'vehicle.offlineNoProfile':
    'Hors ligne — aucun profil de véhicule n’est encore enregistré sur cet appareil.',
  'vehicle.apiEmptyCached':
    'L’API n’a aucun profil enregistré. Affichage du profil enregistré sur cet appareil à {time}. Enregistrez pour l’envoyer.',
  'vehicle.apiUnreachableCached':
    'API inaccessible — utilisation du profil enregistré sur cet appareil à {time}.',
  'vehicle.savedOnDevice':
    'Enregistré sur cet appareil. Reconnectez-vous et enregistrez à nouveau pour l’envoyer à l’API.',
  'vehicle.saved': 'Profil du véhicule enregistré.',
  'vehicle.savedOfflineAfterError':
    'L’API est inaccessible. Enregistré uniquement sur cet appareil ; enregistrez à nouveau une fois en ligne pour l’envoyer.',
  'vehicle.error.number': 'Saisissez un nombre valide.',
  'vehicle.error.negative': 'La valeur ne peut pas être négative.',
  'vehicle.error.max': 'La valeur doit être au plus {max}.',
  'vehicle.error.socRange':
    'Le niveau de charge doit être compris entre 0 et 100.',

  'offline.panel': 'Hors ligne et synchronisation',
  'offline.hazardReports': 'Signalements de danger',
  'offline.nothingWaiting': 'Rien en attente de synchronisation',
  'offline.waiting': '{count} en attente de synchronisation',
  'offline.offlineMap': 'Carte hors ligne',
  'offline.moveMap': 'Déplacez la carte pour choisir une zone.',
  'offline.areaEstimate':
    'Zone actuelle : jusqu’à {count} tuiles (zooms 11–15, max {max}).',
  'offline.downloadingArea': 'Téléchargement de la zone…',
  'offline.downloadArea': 'Télécharger la zone visible',
  'offline.tilesProgress': '{done}/{total} tuiles · {size}',
  'offline.storageUsed': 'Stockage utilisé : {used} sur {quota}',
  'offline.routeMap': 'Carte de l’itinéraire',
  'offline.routeMapDescription':
    'Télécharge les tuiles du couloir de l’itinéraire enregistré (zooms 11–15, jusqu’à {max} tuiles).',
  'offline.downloading': 'Téléchargement…',
  'offline.downloadRoute': 'Télécharger la carte de l’itinéraire enregistré',
  'offline.hazardsState': 'Dangers : {state}',
  'offline.stateNotLoaded': 'Non chargé',
  'offline.noSyncYet': 'Aucun signalement synchronisé pour l’instant',
  'offline.lastSync': 'Dernière synchronisation {time}',
  'offline.syncAria':
    'Synchroniser maintenant les signalements de danger en attente',
  'offline.syncing': 'Synchronisation…',
  'offline.syncNow': 'Synchroniser maintenant',
  'offline.cachedDescription':
    'Carte, dangers, itinéraire et profil du véhicule en cache.',
  'offline.clearCache': 'Vider le cache',
  'offline.clearCacheAria': 'Effacer les données en cache',
  'offline.pendingKept': 'Les signalements de danger en attente sont conservés.',
  'offline.noArea': 'Déplacez la carte sur la zone à conserver.',
  'offline.planRouteFirst': 'Planifiez et enregistrez d’abord un itinéraire.',
  'offline.cacheUnsupported': 'Ce navigateur n’expose pas l’API Cache.',
  'offline.areaTooLarge': 'Cette zone est trop grande pour être mise en cache.',
  'offline.routeTooShort':
    'Planifiez un itinéraire avant de télécharger sa carte.',
  'offline.downloadCancelled': 'Téléchargement annulé.',
  // Offline library: downloads kept on the device and their removal.
  'offline.library.panel': 'Bibliothèque hors ligne',
  'offline.library.description': 'Téléchargements conservés sur cet appareil.',
  'offline.library.total': 'Total sur cet appareil : {size}',
  'offline.library.empty': 'Rien n’a encore été téléchargé.',
  'offline.library.emptyHint':
    'Téléchargez la zone visible ou la carte d’un itinéraire enregistré : elle apparaîtra ici.',
  'offline.library.listAria': 'Éléments hors ligne sur cet appareil',
  'offline.library.kind.mapArea': 'Zone cartographique',
  'offline.library.kind.route': 'Itinéraire',
  'offline.library.kind.hazards': 'Dangers',
  'offline.library.kind.traffic': 'Trafic',
  'offline.library.kind.other': 'Autre',
  'offline.library.tiles': '{count} tuiles',
  'offline.library.lastUsed': 'Dernière utilisation {relative} · {absolute}',
  'offline.library.delete': 'Supprimer',
  'offline.library.deleteAria': 'Supprimer {label} de la bibliothèque hors ligne',
  'offline.library.deleteTitle': 'Supprimer {label} ?',
  'offline.library.deleteIntro': 'Ces éléments seront retirés de cet appareil :',
  'offline.library.deleteTotal': 'Total libéré : {size}',
  'offline.library.deleteRoutes': 'Les itinéraires qui en dépendent seront aussi supprimés :',
  'offline.library.deleteWarnings': 'Avertissements',
  'offline.library.deleteConfirm': 'Supprimer',
  'offline.library.deleting': 'Suppression…',
  'offline.library.closeAria': 'Fermer la confirmation de suppression',
  'offline.library.planFailed':
    'Impossible de déterminer ce qui serait supprimé. Réessayez.',
  'offline.library.deleted': 'Retiré de cet appareil · {size} libérés',
  'offline.library.mapNear': 'Carte autour de {coordinates}',
  'offline.library.routeTo': 'Itinéraire vers {destination}',
  'offline.library.routeCorridor': 'Carte le long de l’itinéraire vers {destination}',
  'offlineQueue.unavailable': 'IndexedDB n’est pas disponible dans ce navigateur.',
  'offlineQueue.openFailed':
    'Impossible d’ouvrir la base de données des signalements hors ligne.',
  'offlineQueue.blocked':
    'La base de données des signalements hors ligne est bloquée par un autre onglet.',
  'offlineQueue.requestFailed':
    'Une requête à la base de données hors ligne a échoué.',
  'offlineQueue.transactionFailed':
    'Une transaction de la base de données hors ligne a échoué.',
  'offlineQueue.transactionAborted':
    'Une transaction de la base de données hors ligne a été annulée.',

  'route.panel': 'Itinéraire',
  'route.origin': 'Départ',
  'route.destination': 'Destination',
  'route.latitude': 'Latitude',
  'route.longitude': 'Longitude',
  'route.useCurrentLocation': 'Utiliser ma position',
  'route.useCurrentLocationAria':
    'Utiliser la dernière position GPS comme départ de l’itinéraire',
  'route.waitingOrigin':
    'En attente de la première position GPS pour définir le départ…',
  'route.usingFix': 'Utilisation de la dernière position GPS de {time}.',
  'route.typeOrigin':
    'Saisissez un départ ou démarrez le suivi pour obtenir une position GPS.',
  'route.typeOriginOrFix':
    'Saisissez un départ ou utilisez la dernière position GPS de {time}.',
  'route.offline':
    'Hors ligne — reconnectez-vous pour planifier un nouvel itinéraire. Le dernier plan en cache reste visible ci-dessous.',
  'route.plan': 'Planifier l’itinéraire',
  'route.planning': 'Planification de l’itinéraire…',
  'route.planningDetail':
    'Planification de l’itinéraire, puis estimation de l’énergie et des arrêts de recharge…',
  'route.showingCachedSuffix':
    'Affichage de l’itinéraire en cache enregistré le {time}.',
  'route.offlineCached':
    'Hors ligne — affichage du plan enregistré sur cet appareil le {time}. L’énergie et la recharge ne sont pas recalculées hors ligne.',
  'route.planned': 'Itinéraire planifié',
  'route.clear': 'Effacer l’itinéraire',
  'route.clearAria': 'Effacer l’itinéraire planifié',
  'route.avgSpeed': 'Vitesse moy.',
  'route.lessThanMinute': 'moins de 1 min',
  'route.energy': 'Énergie de l’itinéraire',
  'route.estimateUnavailable':
    'L’estimation d’énergie n’est pas disponible pour cet itinéraire.',
  'route.socAfter': 'Batterie à l’arrivée',
  'route.noAltitude':
    'Le planificateur n’a pas renvoyé d’altitude ; l’estimation d’énergie suppose donc une route plate.',
  'route.socHint':
    'La batterie à l’arrivée est disponible pour les véhicules électriques avec une capacité de batterie et un niveau de charge enregistrés.',
  'route.chargingPlan': 'Plan de recharge',
  'route.chargingNeedsEstimate':
    'Les arrêts de recharge nécessitent une estimation d’énergie de l’itinéraire.',
  'route.chargingUnavailable':
    'Aucun plan de recharge n’est disponible pour cet itinéraire.',
  'route.chargingNotNeeded':
    'Aucune recharge nécessaire — l’itinéraire est dans l’autonomie actuelle.',
  'route.chargingInfeasible':
    'Non réalisable avec le niveau de charge actuel, la réserve et les bornes le long de cet itinéraire.',
  'route.chargeStop':
    'Recharge {duration} · batterie {arrival} → {departure}',
  'route.totalChargeTime': 'Temps de recharge total : {duration}.',
  'route.footer':
    'L’itinéraire, l’énergie et la recharge sont calculés par l’API Pekwaab. Le mode hors ligne affiche le dernier plan en cache avec son horodatage.',
  'route.cachedSaved': 'Résultat en cache enregistré le {time}',
  'route.liveFetched': 'Résultat en direct obtenu à {time}',
  'route.tooShort':
    'L’itinéraire est trop court pour estimer l’énergie.',
  'route.chargingElectricOnly':
    'La planification de recharge n’est disponible que pour les véhicules électriques.',
  'route.chargingProfile':
    'Enregistrez un profil de véhicule pour planifier les arrêts de recharge.',
  'route.estimateProfile':
    'Enregistrez un profil de véhicule pour estimer l’énergie de cet itinéraire.',
  'route.field.originLat': 'latitude de départ',
  'route.field.originLon': 'longitude de départ',
  'route.field.destinationLat': 'latitude d’arrivée',
  'route.field.destinationLon': 'longitude d’arrivée',
  'route.error.required': 'Saisissez la {field}.',
  'route.error.number': 'Saisissez un nombre valide pour la {field}.',
  'route.error.range': 'La {field} doit être comprise entre {min} et {max}.',

  'unit.wh': 'Wh',
  'unit.kwh': 'kWh',
  'unit.whPerKm': 'Wh/km',
  'unit.liters': 'L',
  'unit.litersPer100Km': 'L/100 km',
  'unit.kg': 'kg',
  'unit.squareMeters': 'm²',
  'unit.percent': '%',

  'app.synced.one': '{count} signalement de danger en file synchronisé.',
  'app.synced.few': '{count} signalements de danger en file synchronisés.',
  'app.synced.many': '{count} signalements de danger en file synchronisés.',
  'app.synced.other': '{count} signalements de danger en file synchronisés.',
  'hazards.count.one': '{count} danger visible',
  'hazards.count.few': '{count} dangers visibles',
  'hazards.count.many': '{count} dangers visibles',
  'hazards.count.other': '{count} dangers visibles',
  'offline.failedReports.one':
    '{count} signalement s’est arrêté après {attempts} tentatives. Utilisez Synchroniser maintenant pour réessayer manuellement.',
  'offline.failedReports.few':
    '{count} signalements se sont arrêtés après {attempts} tentatives. Utilisez Synchroniser maintenant pour réessayer manuellement.',
  'offline.failedReports.many':
    '{count} signalements se sont arrêtés après {attempts} tentatives. Utilisez Synchroniser maintenant pour réessayer manuellement.',
  'offline.failedReports.other':
    '{count} signalements se sont arrêtés après {attempts} tentatives. Utilisez Synchroniser maintenant pour réessayer manuellement.',
  'route.steps': 'Itinéraire',
  'route.step.depart': 'Départ',
  'route.step.arrive': 'Arriver à destination',
  'route.step.continue': 'Continuer',
  'route.step.turn': 'Tournez',
  'route.step.merge': 'Insérez-vous',
  'route.step.fork': 'Restez à la bifurcation',
  'route.step.roundabout': 'Prenez le rond-point',
  'route.step.ramp': 'Prenez la bretelle',
  'route.step.newName': 'Continuer',
  'route.step.unknown': 'Continuer',
  'route.direction.left': 'à gauche',
  'route.direction.right': 'à droite',
  'route.direction.slightLeft': 'légèrement à gauche',
  'route.direction.slightRight': 'légèrement à droite',
  'route.direction.sharpLeft': 'franchement à gauche',
  'route.direction.sharpRight': 'franchement à droite',
  'route.direction.straight': 'tout droit',
  'route.direction.uTurn': 'demi-tour',
  'route.step.onto': 'sur {road}',
  'route.step.none': 'Cet itinéraire n’a pas d’instructions de virage.',
  'alerts.ahead': '{kind} devant · {distance}',
  'alerts.mute': 'Couper les alertes de danger',
  'alerts.unmute': 'Réactiver les alertes de danger',
  'alerts.aria': 'Alerte de danger',
  'upcoming.title': 'Prochains arrêts',
  'upcoming.fuel': 'Carburant',
  'upcoming.charging': 'Recharge',
  'upcoming.lodging': 'Dormir',
  'upcoming.food': 'Manger',
  'upcoming.restroom': 'Toilettes',
  'upcoming.planned': 'Arrêt prévu',
  'upcoming.empty': 'Aucun arrêt trouvé sur cet itinéraire.',
  'upcoming.add': 'Ajouter {name} comme prochain arrêt',
  'upcoming.added': '{name} est maintenant votre prochain arrêt.',
  'common.loading': 'Chargement…',
  'map.locationUnavailable': 'Position indisponible',
  'map.locationDeniedHelp': 'La localisation est bloquée pour ce site. Ouvrez les réglages du site (icône cadenas) → Localisation → Autoriser, puis réessayez.',
  'map.locationWaiting': 'En attente du signal GPS…',
  'map.locationAria': 'Afficher ma position ou expliquer pourquoi elle est indisponible',
  'map.tryAgain': 'Réessayer',
  'map.close': 'Fermer',
  'p2p.peers': '{count} conducteurs à proximité',
  'p2p.aria': 'Réseau entre véhicules',
  'bookmarks.title': 'Lieux enregistrés',
  'bookmarks.save': 'Enregistrer la position actuelle',
  'bookmarks.empty': 'Aucun lieu enregistré pour l’instant.',
  'bookmarks.delete': 'Supprimer {name}',
  'bookmarks.saved': '{name} enregistré.',
  'bookmarks.needFix': 'En attente du signal GPS pour enregistrer ce lieu.',
  'bookmarks.syncError': 'Enregistré localement ; synchronisation dès la connexion.',
  'bookmarks.defaultName': 'Lieu enregistré',
} satisfies LocaleMessages;

export default fr;
