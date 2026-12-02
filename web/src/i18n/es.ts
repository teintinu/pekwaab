import type { LocaleMessages } from './en';

const es = {
  'app.description':
    'Seguimiento de viajes con conciencia energética, perfiles de vehículo y peligros de la comunidad en la carretera.',
  'app.tagline': 'Compañero de conducción con conciencia energética',
  'app.pendingBadge': '{count} en cola',
  'app.pendingAria': 'Reportes de peligro pendientes de sincronizar: {count}',
  'app.mapCredit': 'Datos del mapa © colaboradores de OpenStreetMap.',
  'app.footerVersion':
    'Pekwaab v{version} · El modo sin conexión muestra datos en caché con hora.',
  'app.cacheCleared':
    'Datos en caché borrados. Los reportes de peligro pendientes se conservaron.',
  'app.cacheClearFailed': 'No se pudieron borrar todos los datos en caché.',
  'app.hazardConfirmed': 'Gracias — peligro confirmado.',
  'app.hazardDenied': 'Gracias — peligro marcado como ya no está.',
  'app.hazardQueuedOffline':
    'Sin conexión — peligro guardado en este dispositivo y en cola para sincronizar.',
  'app.hazardReported': 'Peligro reportado. Gracias por ayudar a otros conductores.',
  'app.hazardQueuedApi':
    'No se puede acceder a la API — peligro en cola para sincronizar.',

  'common.language': 'Idioma',
  'common.online': 'Con conexión',
  'common.offline': 'Sin conexión',
  'common.live': 'En vivo',
  'common.cached': 'En caché',
  'common.cancel': 'Cancelar',
  'common.distance': 'Distancia',
  'common.duration': 'Duración',
  'common.speed': 'Velocidad',
  'common.altitude': 'Altitud',
  'common.accuracy': 'Precisión',
  'common.elevationGain': 'Desnivel positivo',
  'toast.dismiss': 'Cerrar notificación',

  'error.cancelled': 'La solicitud se canceló.',
  'error.network':
    'No se puede acceder a la API de Pekwaab. Comprueba que el servidor esté en marcha.',
  'error.requestFailed': 'La solicitud falló con el código {status}.',
  'error.invalidResponse': 'La API devolvió una respuesta no válida.',
  'error.generic': 'Algo salió mal. Inténtalo de nuevo.',

  'geo.denied':
    'Se denegó el permiso de ubicación. Permite el acceso a la ubicación e inténtalo de nuevo.',
  'geo.unavailable':
    'Tu posición no está disponible en este momento. Ve a una zona abierta e inténtalo de nuevo.',
  'geo.timeout': 'Se agotó el tiempo esperando una señal GPS. Seguimos intentándolo…',
  'geo.unsupported': 'Este navegador no admite la geolocalización.',
  'geo.startFailed': 'No se pudo iniciar el seguimiento GPS en este navegador.',
  'geo.readFailed': 'No se pudo leer tu posición.',

  'hazard.kind.accident': 'Accidente',
  'hazard.kind.hazard': 'Peligro',
  'hazard.kind.pothole': 'Bache',
  'hazard.kind.road_closure': 'Carretera cerrada',
  'hazard.kind.construction': 'Obras',
  'hazard.kind.stopped_vehicle': 'Vehículo detenido',
  'hazard.kind.flooding': 'Inundación',
  'hazard.kind.debris': 'Escombros',
  'hazard.kind.animal': 'Animal',
  'hazards.loading': 'Cargando peligros…',
  'hazards.unavailable': 'Peligros no disponibles',
  'hazards.none': 'No hay peligros a la vista',
  'hazards.cachedAt': 'En caché {time}',
  'hazards.updatedAt': 'Actualizado {time}',
  'hazards.retryAria': 'Reintentar la carga de peligros',
  'hazards.offlineNoCache':
    'Estás sin conexión y aún no hay peligros en caché para esta zona.',
  'hazardReport.title': 'Reportar un peligro',
  'hazardReport.closeAria': 'Cerrar el panel de reporte de peligro',
  'hazardReport.kind': 'Tipo de peligro',
  'hazardReport.send': 'Enviar reporte',
  'hazardReport.sending': 'Enviando…',
  'hazardPopup.meta': '{time} · {confidence} de confianza',
  'hazardPopup.votes': '{still} sigue ahí · {denied} ya no está',
  'hazardPopup.stillThere': 'Sigue ahí',
  'hazardPopup.notThere': 'Ya no está',
  'hazardPopup.confirmAria': 'Confirmar que sigue ahí: {kind}',
  'hazardPopup.denyAria': 'Reportar que ya no está: {kind}',

  'map.ariaLabel': 'Mapa de tu viaje y de los peligros de la carretera reportados',
  'map.attribution': 'colaboradores',
  'map.hazardMarker': 'Peligro: {kind}',
  'map.recenter': 'Centrar en mi posición',
  'map.recenterAria': 'Centrar el mapa en mi posición',
  'map.zoomIn': 'Acercar',
  'map.zoomOut': 'Alejar',
  'map.closePopup': 'Cerrar ventana',
  'traffic.kind.jam': 'Atasco',
  'traffic.kind.weather': 'Meteorología',
  'traffic.offlineNoCache': 'Sin conexión y sin tráfico en caché para esta zona.',

  'search.panel': 'Buscar lugares',
  'search.label': 'Buscar un lugar',
  'search.placeholder': 'Combustible, carga, comida…',
  'search.searching': 'Buscando…',
  'search.empty': 'No se encontraron lugares.',
  'search.clear': 'Borrar resultados',

  'tracker.panel': 'Rastreador en vivo',
  'tracker.tracking': 'En seguimiento',
  'tracker.idle': 'Inactivo',
  'tracker.start': 'Iniciar seguimiento',
  'tracker.stop': 'Detener seguimiento',
  'tracker.startAria': 'Iniciar seguimiento GPS',
  'tracker.stopAria': 'Detener seguimiento GPS',
  'tracker.waitingFix': 'Esperando la primera señal GPS…',
  'tracker.noAltitude':
    'Este navegador no informa la altitud, así que las estimaciones de energía tratan la altitud como 0 m.',
  'tracker.liveEnergy': 'Estimación de energía en vivo',
  'tracker.onDevice': 'En el dispositivo',
  'tracker.updating': 'Actualizando',
  'tracker.emptyOffline':
    'Sin conexión — esperando puntos GPS y un perfil de vehículo guardado.',
  'tracker.emptyCollecting': 'Recopilando puntos GPS…',
  'tracker.emptyIdle': 'Inicia el seguimiento para estimar la energía.',
  'tracker.cachedEstimate': 'Estimación en caché · actualizada {time}',
  'tracker.averageSpeed': 'Velocidad media',
  'tracker.breakdown':
    'Rodadura {rolling} · Aerodinámica {aero} · Pendiente {grade} · Auxiliares {aux}',
  'tracker.fuelNote': 'Combustible {value}',

  'vehicle.panel': 'Perfil del vehículo',
  'vehicle.kindLabel': 'Tipo de vehículo',
  'vehicle.kind.electric': 'Eléctrico',
  'vehicle.kind.combustion': 'Combustión',
  'vehicle.kind.hybrid': 'Híbrido',
  'vehicle.field.battery': 'Batería utilizable',
  'vehicle.field.referenceConsumption': 'Consumo de referencia',
  'vehicle.field.fuelConsumption': 'Consumo de combustible',
  'vehicle.field.tank': 'Capacidad del depósito',
  'vehicle.field.mass': 'Masa',
  'vehicle.field.dragArea': 'Área de arrastre',
  'vehicle.field.soc': 'Estado de carga',
  'vehicle.reload': 'Recargar',
  'vehicle.reloadAria': 'Recargar el perfil del vehículo desde la API',
  'vehicle.save': 'Guardar perfil',
  'vehicle.saving': 'Guardando…',
  'vehicle.loadingHint': 'Cargando el perfil guardado…',
  'vehicle.offlineHint':
    'Sin conexión — los cambios se guardan solo en este dispositivo.',
  'vehicle.filledHint': 'Deja vacíos los campos que no se apliquen a este vehículo.',
  'vehicle.emptyHint':
    'Aún no hay ningún perfil guardado. Rellena los campos y guarda.',
  'vehicle.offlineCached':
    'Sin conexión — usando el perfil guardado en este dispositivo a las {time}.',
  'vehicle.offlineNoProfile':
    'Sin conexión — aún no hay ningún perfil de vehículo guardado en este dispositivo.',
  'vehicle.apiEmptyCached':
    'La API no tiene un perfil guardado. Mostrando el perfil guardado en este dispositivo a las {time}. Guarda para subirlo.',
  'vehicle.apiUnreachableCached':
    'API inaccesible — usando el perfil guardado en este dispositivo a las {time}.',
  'vehicle.savedOnDevice':
    'Guardado en este dispositivo. Vuelve a conectarte y guarda de nuevo para subirlo a la API.',
  'vehicle.saved': 'Perfil del vehículo guardado.',
  'vehicle.savedOfflineAfterError':
    'No se puede acceder a la API. Guardado solo en este dispositivo; vuelve a guardar cuando tengas conexión para subirlo.',
  'vehicle.error.number': 'Introduce un número válido.',
  'vehicle.error.negative': 'El valor no puede ser negativo.',
  'vehicle.error.max': 'El valor debe ser como máximo {max}.',
  'vehicle.error.socRange': 'El estado de carga debe estar entre 0 y 100.',

  'offline.panel': 'Sin conexión y sincronización',
  'offline.hazardReports': 'Reportes de peligro',
  'offline.nothingWaiting': 'Nada pendiente de sincronizar',
  'offline.waiting': 'En cola: {count}',
  'offline.offlineMap': 'Mapa sin conexión',
  'offline.moveMap': 'Mueve el mapa para elegir una zona.',
  'offline.areaEstimate':
    'Zona actual: hasta {count} teselas (zooms 11–15, máx. {max}).',
  'offline.downloadingArea': 'Descargando zona…',
  'offline.downloadArea': 'Descargar la zona visible',
  'offline.tilesProgress': '{done}/{total} teselas · {size}',
  'offline.storageUsed': 'Almacenamiento usado: {used} de {quota}',
  'offline.routeMap': 'Mapa de la ruta',
  'offline.routeMapDescription':
    'Descarga teselas para el corredor de la ruta guardada (zooms 11–15, hasta {max} teselas).',
  'offline.downloading': 'Descargando…',
  'offline.downloadRoute': 'Descargar mapa de la ruta guardada',
  'offline.hazardsState': 'Peligros: {state}',
  'offline.stateNotLoaded': 'No cargado',
  'offline.noSyncYet': 'Aún no se ha sincronizado ningún reporte',
  'offline.lastSync': 'Última sincronización {time}',
  'offline.syncAria': 'Sincronizar ahora los reportes de peligro pendientes',
  'offline.syncing': 'Sincronizando…',
  'offline.syncNow': 'Sincronizar ahora',
  'offline.cachedDescription': 'Mapa, peligros, ruta y perfil del vehículo en caché.',
  'offline.clearCache': 'Borrar caché',
  'offline.clearCacheAria': 'Borrar los datos en caché',
  'offline.pendingKept': 'Los reportes de peligro pendientes se conservan.',
  'offline.noArea': 'Mueve el mapa a la zona que quieres conservar.',
  'offline.planRouteFirst': 'Planifica y guarda primero una ruta.',
  'offline.cacheUnsupported': 'Este navegador no expone la API de caché.',
  'offline.areaTooLarge': 'Esta zona es demasiado grande para guardarla en caché.',
  'offline.routeTooShort': 'Planifica una ruta antes de descargar su mapa.',
  'offline.downloadCancelled': 'Descarga cancelada.',
  'offlineQueue.unavailable': 'IndexedDB no está disponible en este navegador.',
  'offlineQueue.openFailed':
    'No se pudo abrir la base de datos de reportes sin conexión.',
  'offlineQueue.blocked':
    'La base de datos de reportes sin conexión está bloqueada por otra pestaña.',
  'offlineQueue.requestFailed':
    'Falló una solicitud a la base de datos sin conexión.',
  'offlineQueue.transactionFailed':
    'Falló una transacción de la base de datos sin conexión.',
  'offlineQueue.transactionAborted':
    'Se abortó una transacción de la base de datos sin conexión.',

  'route.panel': 'Ruta',
  'route.origin': 'Origen',
  'route.destination': 'Destino',
  'route.latitude': 'Latitud',
  'route.longitude': 'Longitud',
  'route.useCurrentLocation': 'Usar la ubicación actual',
  'route.useCurrentLocationAria':
    'Usar la última señal GPS como origen de la ruta',
  'route.waitingOrigin': 'Esperando la primera señal GPS para fijar el origen…',
  'route.usingFix': 'Usando la última señal GPS de las {time}.',
  'route.typeOrigin':
    'Escribe un origen o inicia el seguimiento para obtener una señal GPS.',
  'route.typeOriginOrFix':
    'Escribe un origen o usa la última señal GPS de las {time}.',
  'route.offline':
    'Sin conexión — vuelve a conectarte para planificar una ruta nueva. El último plan en caché sigue visible abajo.',
  'route.plan': 'Planificar ruta',
  'route.planning': 'Planificando ruta…',
  'route.planningDetail':
    'Planificando la ruta y estimando la energía y las paradas de carga…',
  'route.showingCachedSuffix': 'Mostrando la ruta en caché guardada el {time}.',
  'route.offlineCached':
    'Sin conexión — mostrando el plan guardado en este dispositivo el {time}. La energía y la carga no se recalculan sin conexión.',
  'route.planned': 'Ruta planificada',
  'route.clear': 'Borrar ruta',
  'route.clearAria': 'Borrar la ruta planificada',
  'route.avgSpeed': 'Velocidad media',
  'route.lessThanMinute': 'menos de 1 min',
  'route.energy': 'Energía de la ruta',
  'route.estimateUnavailable':
    'La estimación de energía no está disponible para esta ruta.',
  'route.socAfter': 'Batería al llegar',
  'route.noAltitude':
    'El planificador no devolvió altitud, así que la estimación de energía supone una carretera plana.',
  'route.socHint':
    'La batería al llegar está disponible para vehículos eléctricos con capacidad de batería y estado de carga guardados.',
  'route.chargingPlan': 'Plan de carga',
  'route.chargingNeedsEstimate':
    'Las paradas de carga necesitan una estimación de energía de la ruta.',
  'route.chargingUnavailable':
    'No hay ningún plan de carga disponible para esta ruta.',
  'route.chargingNotNeeded':
    'No hace falta cargar — la ruta está dentro de la autonomía actual.',
  'route.chargingInfeasible':
    'No es viable con el estado de carga actual, la reserva y las estaciones a lo largo de esta ruta.',
  'route.chargeStop': 'Cargar {duration} · batería {arrival} → {departure}',
  'route.totalChargeTime': 'Tiempo total de carga: {duration}.',
  'route.footer':
    'La ruta, la energía y la carga las calcula la API de Pekwaab. El modo sin conexión muestra el último plan en caché con su hora.',
  'route.cachedSaved': 'Resultado en caché guardado el {time}',
  'route.liveFetched': 'Resultado en vivo obtenido a las {time}',
  'route.tooShort': 'La ruta es demasiado corta para estimar la energía.',
  'route.chargingElectricOnly':
    'La planificación de carga solo está disponible para vehículos eléctricos.',
  'route.chargingProfile':
    'Guarda un perfil de vehículo para planificar paradas de carga.',
  'route.estimateProfile':
    'Guarda un perfil de vehículo para estimar la energía de esta ruta.',
  'route.field.originLat': 'latitud del origen',
  'route.field.originLon': 'longitud del origen',
  'route.field.destinationLat': 'latitud del destino',
  'route.field.destinationLon': 'longitud del destino',
  'route.error.required': 'Introduce la {field}.',
  'route.error.number': 'Introduce un número válido para la {field}.',
  'route.error.range': 'La {field} debe estar entre {min} y {max}.',

  'unit.wh': 'Wh',
  'unit.kwh': 'kWh',
  'unit.whPerKm': 'Wh/km',
  'unit.liters': 'L',
  'unit.litersPer100Km': 'L/100 km',
  'unit.kg': 'kg',
  'unit.squareMeters': 'm²',
  'unit.percent': '%',

  'app.synced.one': '{count} reporte de peligro en cola sincronizado.',
  'app.synced.few': '{count} reportes de peligro en cola sincronizados.',
  'app.synced.many': '{count} reportes de peligro en cola sincronizados.',
  'app.synced.other': '{count} reportes de peligro en cola sincronizados.',
  'hazards.count.one': '{count} peligro a la vista',
  'hazards.count.few': '{count} peligros a la vista',
  'hazards.count.many': '{count} peligros a la vista',
  'hazards.count.other': '{count} peligros a la vista',
  'offline.failedReports.one':
    '{count} reporte se detuvo tras {attempts} intentos. Usa Sincronizar ahora para reintentarlo manualmente.',
  'offline.failedReports.few':
    '{count} reportes se detuvieron tras {attempts} intentos. Usa Sincronizar ahora para reintentarlos manualmente.',
  'offline.failedReports.many':
    '{count} reportes se detuvieron tras {attempts} intentos. Usa Sincronizar ahora para reintentarlos manualmente.',
  'offline.failedReports.other':
    '{count} reportes se detuvieron tras {attempts} intentos. Usa Sincronizar ahora para reintentarlos manualmente.',
  'route.steps': 'Indicaciones',
  'route.step.depart': 'Salir',
  'route.step.arrive': 'Llegar al destino',
  'route.step.continue': 'Continuar',
  'route.step.turn': 'Gira',
  'route.step.merge': 'Incorpórate',
  'route.step.fork': 'Mantente en la bifurcación',
  'route.step.roundabout': 'Toma la rotonda',
  'route.step.ramp': 'Toma la incorporación',
  'route.step.newName': 'Continuar',
  'route.step.unknown': 'Continuar',
  'route.direction.left': 'izquierda',
  'route.direction.right': 'derecha',
  'route.direction.slightLeft': 'ligeramente a la izquierda',
  'route.direction.slightRight': 'ligeramente a la derecha',
  'route.direction.sharpLeft': 'bruscamente a la izquierda',
  'route.direction.sharpRight': 'bruscamente a la derecha',
  'route.direction.straight': 'recto',
  'route.direction.uTurn': 'cambio de sentido',
  'route.step.onto': 'hacia {road}',
  'route.step.none': 'Esta ruta no tiene indicaciones de giro.',
} satisfies LocaleMessages;

export default es;
