import type { LocaleMessages } from './en';

const pt = {
  'app.description':
    'Rastreamento de viagens com foco em energia, perfis de veículos e perigos de trânsito da comunidade.',
  'app.tagline': 'Companheiro de condução com foco em energia',
  'app.pendingBadge': '{count} em espera',
  'app.pendingAria': 'Relatórios de perigo a aguardar sincronização: {count}',
  'app.mapCredit': 'Dados do mapa © contribuidores do OpenStreetMap.',
  'app.footerVersion':
    'Pekwaab v{version} · O modo offline mostra dados em cache com hora.',
  'app.cacheCleared':
    'Dados em cache limpos. Os relatórios de perigo pendentes foram mantidos.',
  'app.cacheClearFailed': 'Não foi possível limpar todos os dados em cache.',
  'app.hazardConfirmed': 'Obrigado — perigo confirmado.',
  'app.hazardDenied': 'Obrigado — perigo marcado como já não está lá.',
  'app.hazardQueuedOffline':
    'Sem ligação — perigo guardado neste dispositivo e em fila para sincronização.',
  'app.hazardReported': 'Perigo comunicado. Obrigado por ajudar outros condutores.',
  'app.hazardQueuedApi': 'A API está inacessível — perigo em fila para sincronização.',

  'common.language': 'Idioma',
  'common.online': 'Com ligação',
  'common.offline': 'Sem ligação',
  'common.live': 'Ao vivo',
  'common.cached': 'Em cache',
  'common.cancel': 'Cancelar',
  'common.distance': 'Distância',
  'common.duration': 'Duração',
  'common.speed': 'Velocidade',
  'common.altitude': 'Altitude',
  'common.accuracy': 'Precisão',
  'common.elevationGain': 'Ganho de elevação',
  'toast.dismiss': 'Fechar notificação',

  'error.cancelled': 'O pedido foi cancelado.',
  'error.network':
    'Não é possível contactar a API do Pekwaab. Verifique se o servidor está a funcionar.',
  'error.requestFailed': 'O pedido falhou com o código {status}.',
  'error.invalidResponse': 'A API devolveu uma resposta inválida.',
  'error.generic': 'Algo correu mal. Tente novamente.',

  'geo.denied':
    'A permissão de localização foi negada. Permita o acesso à localização e tente novamente.',
  'geo.unavailable':
    'A sua posição não está disponível de momento. Dirija-se a uma zona aberta e tente novamente.',
  'geo.timeout': 'Tempo esgotado à espera de um sinal GPS. A continuar…',
  'geo.unsupported': 'Este navegador não suporta geolocalização.',
  'geo.startFailed': 'Não foi possível iniciar o rastreamento GPS neste navegador.',
  'geo.readFailed': 'Não foi possível ler a sua posição.',

  'hazard.kind.accident': 'Acidente',
  'hazard.kind.hazard': 'Perigo',
  'hazard.kind.pothole': 'Buraco',
  'hazard.kind.road_closure': 'Estrada fechada',
  'hazard.kind.construction': 'Obras',
  'hazard.kind.stopped_vehicle': 'Veículo parado',
  'hazard.kind.flooding': 'Inundação',
  'hazard.kind.debris': 'Detritos',
  'hazard.kind.animal': 'Animal',
  'hazards.loading': 'A carregar perigos…',
  'hazards.unavailable': 'Perigos indisponíveis',
  'hazards.none': 'Sem perigos à vista',
  'hazards.cachedAt': 'Em cache {time}',
  'hazards.updatedAt': 'Atualizado {time}',
  'hazards.retryAria': 'Tentar carregar os perigos novamente',
  'hazards.offlineNoCache':
    'Está sem ligação e ainda não há perigos em cache para esta área.',
  'hazardReport.title': 'Comunicar um perigo',
  'hazardReport.closeAria': 'Fechar o painel de comunicação de perigo',
  'hazardReport.kind': 'Tipo de perigo',
  'hazardReport.send': 'Enviar relatório',
  'hazardReport.sending': 'A enviar…',
  'hazardPopup.meta': '{time} · {confidence} de confiança',
  'hazardPopup.votes': '{still} ainda lá · {denied} já não está',
  'hazardPopup.stillThere': 'Ainda lá',
  'hazardPopup.notThere': 'Já não está',
  'hazardPopup.confirmAria': 'Confirmar que ainda está lá: {kind}',
  'hazardPopup.denyAria': 'Comunicar que já não está lá: {kind}',

  'map.ariaLabel': 'Mapa da sua viagem e dos perigos de trânsito comunicados',
  'map.attribution': 'contribuidores',
  'map.hazardMarker': 'Perigo: {kind}',
  'map.recenter': 'Centrar na minha posição',
  'map.recenterAria': 'Centrar o mapa na minha posição',
  'map.zoomIn': 'Aumentar zoom',
  'map.zoomOut': 'Reduzir zoom',
  'map.closePopup': 'Fechar janela',
  'traffic.kind.jam': 'Engarrafamento',
  'traffic.kind.weather': 'Meteorologia',
  'traffic.offlineNoCache': 'Sem ligação e sem trânsito em cache para esta área.',

  'search.panel': 'Pesquisar locais',
  'search.label': 'Pesquisar um local',
  'search.placeholder': 'Combustível, carregamento, comida…',
  'search.searching': 'A pesquisar…',
  'search.empty': 'Nenhum local encontrado.',
  'search.clear': 'Limpar resultados',

  'tracker.panel': 'Rastreador ao vivo',
  'tracker.tracking': 'A rastrear',
  'tracker.idle': 'Inativo',
  'tracker.start': 'Iniciar rastreamento',
  'tracker.stop': 'Parar rastreamento',
  'tracker.startAria': 'Iniciar rastreamento GPS',
  'tracker.stopAria': 'Parar rastreamento GPS',
  'tracker.waitingFix': 'À espera do primeiro sinal GPS…',
  'tracker.noAltitude':
    'Este navegador não comunica a altitude, por isso as estimativas de energia assumem 0 m.',
  'tracker.liveEnergy': 'Estimativa de energia ao vivo',
  'tracker.onDevice': 'No dispositivo',
  'tracker.updating': 'A atualizar',
  'tracker.emptyOffline':
    'Sem ligação — à espera de pontos GPS e de um perfil de veículo guardado.',
  'tracker.emptyCollecting': 'A recolher pontos GPS…',
  'tracker.emptyIdle': 'Inicie o rastreamento para estimar a energia.',
  'tracker.cachedEstimate': 'Estimativa em cache · atualizada {time}',
  'tracker.averageSpeed': 'Velocidade média',
  'tracker.breakdown':
    'Rolamento {rolling} · Aerodinâmica {aero} · Inclinação {grade} · Auxiliares {aux}',
  'tracker.fuelNote': 'Combustível {value}',

  'vehicle.panel': 'Perfil do veículo',
  'vehicle.kindLabel': 'Tipo de veículo',
  'vehicle.kind.electric': 'Elétrico',
  'vehicle.kind.combustion': 'Combustão',
  'vehicle.kind.hybrid': 'Híbrido',
  'vehicle.field.battery': 'Bateria utilizável',
  'vehicle.field.referenceConsumption': 'Consumo de referência',
  'vehicle.field.fuelConsumption': 'Consumo de combustível',
  'vehicle.field.tank': 'Capacidade do depósito',
  'vehicle.field.mass': 'Massa',
  'vehicle.field.dragArea': 'Área de arrasto',
  'vehicle.field.soc': 'Estado de carga',
  'vehicle.reload': 'Recarregar',
  'vehicle.reloadAria': 'Recarregar o perfil do veículo a partir da API',
  'vehicle.save': 'Guardar perfil',
  'vehicle.saving': 'A guardar…',
  'vehicle.loadingHint': 'A carregar o perfil guardado…',
  'vehicle.offlineHint':
    'Sem ligação — as alterações ficam guardadas apenas neste dispositivo.',
  'vehicle.filledHint': 'Deixe os campos vazios quando não se aplicam a este veículo.',
  'vehicle.emptyHint': 'Ainda não há perfil de veículo guardado. Preencha os campos e guarde.',
  'vehicle.offlineCached':
    'Sem ligação — a usar o perfil guardado neste dispositivo em {time}.',
  'vehicle.offlineNoProfile':
    'Sem ligação — ainda não há perfil de veículo guardado neste dispositivo.',
  'vehicle.apiEmptyCached':
    'A API não tem um perfil guardado. A mostrar o perfil guardado neste dispositivo em {time}. Guarde para o enviar.',
  'vehicle.apiUnreachableCached':
    'API inacessível — a usar o perfil guardado neste dispositivo em {time}.',
  'vehicle.savedOnDevice':
    'Guardado neste dispositivo. Volte a ligar-se e guarde novamente para enviar para a API.',
  'vehicle.saved': 'Perfil do veículo guardado.',
  'vehicle.savedOfflineAfterError':
    'A API está inacessível. Guardado apenas neste dispositivo; guarde novamente quando estiver online para o enviar.',
  'vehicle.error.number': 'Introduza um número válido.',
  'vehicle.error.negative': 'O valor não pode ser negativo.',
  'vehicle.error.max': 'O valor deve ser no máximo {max}.',
  'vehicle.error.socRange': 'O estado de carga deve estar entre 0 e 100.',

  'offline.panel': 'Sem ligação e sincronização',
  'offline.hazardReports': 'Relatórios de perigo',
  'offline.nothingWaiting': 'Nada à espera de sincronização',
  'offline.waiting': '{count} à espera de sincronização',
  'offline.offlineMap': 'Mapa sem ligação',
  'offline.moveMap': 'Mova o mapa para escolher uma área.',
  'offline.areaEstimate': 'Área atual: até {count} mosaicos (zooms 11–15, máx. {max}).',
  'offline.downloadingArea': 'A transferir área…',
  'offline.downloadArea': 'Transferir a área visível',
  'offline.tilesProgress': '{done}/{total} mosaicos · {size}',
  'offline.storageUsed': 'Armazenamento usado: {used} de {quota}',
  'offline.routeMap': 'Mapa do percurso',
  'offline.routeMapDescription':
    'Transfere mosaicos para o corredor do percurso guardado (zooms 11–15, até {max} mosaicos).',
  'offline.downloading': 'A transferir…',
  'offline.downloadRoute': 'Transferir mapa do percurso guardado',
  'offline.hazardsState': 'Perigos: {state}',
  'offline.stateNotLoaded': 'Não carregado',
  'offline.noSyncYet': 'Ainda não foram sincronizados relatórios',
  'offline.lastSync': 'Última sincronização {time}',
  'offline.syncAria': 'Sincronizar agora os relatórios de perigo pendentes',
  'offline.syncing': 'A sincronizar…',
  'offline.syncNow': 'Sincronizar agora',
  'offline.cachedDescription': 'Mapa, perigos, percurso e perfil do veículo em cache.',
  'offline.clearCache': 'Limpar cache',
  'offline.clearCacheAria': 'Limpar os dados em cache',
  'offline.pendingKept': 'Os relatórios de perigo pendentes são mantidos.',
  'offline.noArea': 'Mova o mapa para a área que quer guardar.',
  'offline.planRouteFirst': 'Planeie e guarde primeiro um percurso.',
  'offline.cacheUnsupported': 'Este navegador não disponibiliza a Cache API.',
  'offline.areaTooLarge': 'Esta área é demasiado grande para guardar em cache.',
  'offline.routeTooShort': 'Planeie um percurso antes de transferir o mapa.',
  'offline.downloadCancelled': 'Transferência cancelada.',
  'offlineQueue.unavailable': 'O IndexedDB não está disponível neste navegador.',
  'offlineQueue.openFailed':
    'Não foi possível abrir a base de dados de relatórios offline.',
  'offlineQueue.blocked':
    'A base de dados de relatórios offline está bloqueada por outro separador.',
  'offlineQueue.requestFailed': 'Um pedido à base de dados offline falhou.',
  'offlineQueue.transactionFailed':
    'Uma transação da base de dados offline falhou.',
  'offlineQueue.transactionAborted':
    'Uma transação da base de dados offline foi abortada.',

  'route.panel': 'Percurso',
  'route.origin': 'Origem',
  'route.destination': 'Destino',
  'route.latitude': 'Latitude',
  'route.longitude': 'Longitude',
  'route.useCurrentLocation': 'Usar a localização atual',
  'route.useCurrentLocationAria':
    'Usar o último sinal GPS como origem do percurso',
  'route.waitingOrigin': 'À espera do primeiro sinal GPS para definir a origem…',
  'route.usingFix': 'A usar o último sinal GPS de {time}.',
  'route.typeOrigin':
    'Introduza uma origem ou inicie o rastreamento para obter um sinal GPS.',
  'route.typeOriginOrFix':
    'Introduza uma origem ou use o último sinal GPS de {time}.',
  'route.offline':
    'Sem ligação — volte a ligar-se para planear um novo percurso. O último plano em cache continua visível abaixo.',
  'route.plan': 'Planear percurso',
  'route.planning': 'A planear percurso…',
  'route.planningDetail':
    'A planear o percurso e a estimar energia e paragens de carregamento…',
  'route.showingCachedSuffix': 'A mostrar o percurso em cache guardado em {time}.',
  'route.offlineCached':
    'Sem ligação — a mostrar o plano guardado neste dispositivo em {time}. A energia e o carregamento não são recalculados offline.',
  'route.planned': 'Percurso planeado',
  'route.clear': 'Limpar percurso',
  'route.clearAria': 'Limpar o percurso planeado',
  'route.avgSpeed': 'Velocidade média',
  'route.lessThanMinute': 'menos de 1 min',
  'route.energy': 'Energia do percurso',
  'route.estimateUnavailable':
    'A estimativa de energia não está disponível para este percurso.',
  'route.socAfter': 'Bateria à chegada',
  'route.noAltitude':
    'O planeador não devolveu altitude, por isso a estimativa de energia assume um trajeto plano.',
  'route.socHint':
    'A bateria à chegada está disponível para veículos elétricos com capacidade de bateria e estado de carga guardados.',
  'route.chargingPlan': 'Plano de carregamento',
  'route.chargingNeedsEstimate':
    'As paragens de carregamento precisam de uma estimativa de energia do percurso.',
  'route.chargingUnavailable':
    'Não há plano de carregamento disponível para este percurso.',
  'route.chargingNotNeeded':
    'Não é necessário carregar — o percurso está dentro da autonomia atual.',
  'route.chargingInfeasible':
    'Não é viável com o estado de carga atual, a reserva e as estações ao longo deste percurso.',
  'route.chargeStop': 'Carregar {duration} · bateria {arrival} → {departure}',
  'route.totalChargeTime': 'Tempo total de carregamento: {duration}.',
  'route.footer':
    'O percurso, a energia e o carregamento são calculados pela API do Pekwaab. O modo offline mostra o último plano em cache com a respetiva hora.',
  'route.cachedSaved': 'Resultado em cache guardado em {time}',
  'route.liveFetched': 'Resultado ao vivo obtido em {time}',
  'route.tooShort': 'O percurso é demasiado curto para estimar energia.',
  'route.chargingElectricOnly':
    'O planeamento de carregamento só está disponível para veículos elétricos.',
  'route.chargingProfile':
    'Guarde um perfil de veículo para planear paragens de carregamento.',
  'route.estimateProfile':
    'Guarde um perfil de veículo para estimar a energia deste percurso.',
  'route.field.originLat': 'latitude da origem',
  'route.field.originLon': 'longitude da origem',
  'route.field.destinationLat': 'latitude do destino',
  'route.field.destinationLon': 'longitude do destino',
  'route.error.required': 'Introduza a {field}.',
  'route.error.number': 'Introduza um número válido para a {field}.',
  'route.error.range': 'A {field} deve estar entre {min} e {max}.',

  'unit.wh': 'Wh',
  'unit.kwh': 'kWh',
  'unit.whPerKm': 'Wh/km',
  'unit.liters': 'l',
  'unit.litersPer100Km': 'l/100 km',
  'unit.kg': 'kg',
  'unit.squareMeters': 'm²',
  'unit.percent': '%',

  'app.synced.one': '{count} relatório de perigo em fila sincronizado.',
  'app.synced.few': '{count} relatórios de perigo em fila sincronizados.',
  'app.synced.many': '{count} relatórios de perigo em fila sincronizados.',
  'app.synced.other': '{count} relatórios de perigo em fila sincronizados.',
  'hazards.count.one': '{count} perigo à vista',
  'hazards.count.few': '{count} perigos à vista',
  'hazards.count.many': '{count} perigos à vista',
  'hazards.count.other': '{count} perigos à vista',
  'offline.failedReports.one':
    '{count} relatório parou após {attempts} tentativas. Use Sincronizar agora para tentar manualmente.',
  'offline.failedReports.few':
    '{count} relatórios pararam após {attempts} tentativas. Use Sincronizar agora para tentar manualmente.',
  'offline.failedReports.many':
    '{count} relatórios pararam após {attempts} tentativas. Use Sincronizar agora para tentar manualmente.',
  'offline.failedReports.other':
    '{count} relatórios pararam após {attempts} tentativas. Use Sincronizar agora para tentar manualmente.',
} satisfies LocaleMessages;

export default pt;
