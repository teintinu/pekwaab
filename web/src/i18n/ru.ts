import type { LocaleMessages } from './en';

const ru = {
  'app.description':
    'Отслеживание поездок с учётом энергии, профили автомобилей и опасности на дорогах от сообщества.',
  'app.tagline': 'Спутник вождения',
  'app.pendingBadge': '{count} в очереди',
  'app.pendingAria': 'Сигналы об опасности ждут синхронизации: {count}',
  'app.mapCredit': 'Данные карты © участники OpenStreetMap.',
  'app.footerVersion':
    'Pekwaab v{version} · В офлайн-режиме показаны кэшированные данные с отметкой времени.',
  'app.cacheCleared':
    'Кэшированные данные очищены. Отложенные сигналы об опасности сохранены.',
  'app.cacheClearFailed': 'Не удалось очистить все кэшированные данные.',
  'app.hazardConfirmed': 'Спасибо — опасность подтверждена.',
  'app.hazardDenied': 'Спасибо — отмечено, что опасности больше нет.',
  'app.hazardQueuedOffline':
    'Нет сети — опасность сохранена на устройстве и поставлена в очередь на синхронизацию.',
  'app.hazardReported':
    'Опасность передана. Спасибо, что помогаете другим водителям.',
  'app.hazardQueuedApi':
    'API недоступен — опасность поставлена в очередь на синхронизацию.',

  'common.language': 'Язык',
  'common.online': 'В сети',
  'common.offline': 'Нет сети',
  'common.live': 'Актуально',
  'common.cached': 'Из кэша',
  'common.cancel': 'Отмена',
  'common.distance': 'Расстояние',
  'common.duration': 'Длительность',
  'common.speed': 'Скорость',
  'common.altitude': 'Высота',
  'common.accuracy': 'Точность',
  'common.elevationGain': 'Набор высоты',
  'toast.dismiss': 'Закрыть уведомление',

  'error.cancelled': 'Запрос отменён.',
  'error.network':
    'Не удаётся подключиться к API Pekwaab. Проверьте, что сервер запущен.',
  'error.requestFailed': 'Запрос завершился с ошибкой, код {status}.',
  'error.invalidResponse': 'API вернул некорректный ответ.',
  'error.generic': 'Что-то пошло не так. Попробуйте ещё раз.',

  'geo.denied':
    'Доступ к геолокации запрещён. Разрешите доступ к местоположению и попробуйте ещё раз.',
  'geo.unavailable':
    'Ваше местоположение сейчас недоступно. Перейдите на открытое место и попробуйте ещё раз.',
  'geo.timeout':
    'Истекло время ожидания сигнала GPS. Продолжаем попытки…',
  'geo.unsupported': 'Этот браузер не поддерживает геолокацию.',
  'geo.startFailed':
    'Не удалось запустить отслеживание GPS в этом браузере.',
  'geo.readFailed': 'Не удалось определить ваше местоположение.',

  'hazard.kind.accident': 'Авария',
  'hazard.kind.hazard': 'Опасность',
  'hazard.kind.pothole': 'Яма',
  'hazard.kind.road_closure': 'Дорога перекрыта',
  'hazard.kind.construction': 'Дорожные работы',
  'hazard.kind.stopped_vehicle': 'Стоящий автомобиль',
  'hazard.kind.flooding': 'Затопление',
  'hazard.kind.debris': 'Обломки',
  'hazard.kind.animal': 'Животное',
  'hazards.loading': 'Загрузка опасностей…',
  'hazards.unavailable': 'Опасности недоступны',
  'hazards.none': 'Опасностей в зоне видимости нет',
  'hazards.cachedAt': 'Кэш: {time}',
  'hazards.updatedAt': 'Обновлено: {time}',
  'hazards.retryAria': 'Повторить загрузку опасностей',
  'hazards.offlineNoCache':
    'Нет сети, и для этого района ещё нет кэшированных опасностей.',
  'hazardReport.title': 'Сообщить об опасности',
  'hazardReport.closeAria': 'Закрыть панель сообщения об опасности',
  'hazardReport.kind': 'Тип опасности',
  'hazardReport.send': 'Отправить сообщение',
  'hazardReport.sending': 'Отправка…',
  'hazardPopup.meta': '{time} · уверенность {confidence}',
  'hazardPopup.votes': '{still} всё ещё там · {denied} уже нет',
  'hazardPopup.stillThere': 'Всё ещё там',
  'hazardPopup.notThere': 'Уже нет',
  'hazardPopup.confirmAria':
    'Подтвердить, что опасность «{kind}» всё ещё там',
  'hazardPopup.denyAria': 'Сообщить, что опасности «{kind}» больше нет',

  'map.ariaLabel': 'Карта поездки и сообщённых опасностей на дороге',
  'map.attribution': 'участники',
  'map.hazardMarker': 'Опасность: {kind}',
  'map.recenter': 'Центрировать на моём местоположении',
  'map.recenterAria': 'Центрировать карту на моём местоположении',
  'map.zoomIn': 'Приблизить',
  'map.zoomOut': 'Отдалить',
  'map.closePopup': 'Закрыть окно',
  'traffic.kind.jam': 'Пробка',
  'traffic.kind.weather': 'Погода',
  'traffic.offlineNoCache':
    'Нет сети, и для этого района нет кэшированных данных о пробках.',

  'search.panel': 'Поиск мест',
  'search.label': 'Найти место',
  'search.placeholder': 'Топливо, зарядка, еда…',
  'search.searching': 'Поиск…',
  'search.empty': 'Места не найдены.',
  'search.clear': 'Очистить результаты',

  'tracker.panel': 'Отслеживание в реальном времени',
  'tracker.tracking': 'Идёт отслеживание',
  'tracker.idle': 'Неактивно',
  'tracker.start': 'Начать отслеживание',
  'tracker.stop': 'Остановить отслеживание',
  'tracker.startAria': 'Начать отслеживание GPS',
  'tracker.stopAria': 'Остановить отслеживание GPS',
  'tracker.waitingFix': 'Ожидание первого сигнала GPS…',
  'tracker.noAltitude':
    'Браузер не сообщает высоту, поэтому при оценке энергии высота считается равной 0 м.',
  'tracker.liveEnergy': 'Оценка энергии в реальном времени',
  'tracker.onDevice': 'На устройстве',
  'tracker.updating': 'Обновление',
  'tracker.emptyOffline':
    'Нет сети — ожидание точек GPS и сохранённого профиля автомобиля.',
  'tracker.emptyCollecting': 'Сбор точек GPS…',
  'tracker.emptyIdle':
    'Начните отслеживание, чтобы оценить энергию.',
  'tracker.cachedEstimate': 'Кэшированная оценка · обновлено {time}',
  'tracker.averageSpeed': 'Средняя скорость',
  'tracker.breakdown':
    'Качение {rolling} · Аэродинамика {aero} · Уклон {grade} · Доп. расход {aux}',
  'tracker.fuelNote': 'Топливо {value}',

  "hud.settings": "Индикаторы",
  "hud.details": "Подробности",
  "hud.hideDetails": "Скрыть подробности",
  "hud.next": "Далее",
  "hud.noRoute": "Постройте маршрут, чтобы увидеть следующий манёвр",
  "hud.eta": "Прибытие",
  "hud.time": "Время",
  "hud.start": "Старт",
  "hud.stop": "Стоп",
  "hud.driving": "В пути",
  "vehicle.energySources": "Источники энергии",
  "energy.electric": "Электро",
  "energy.gasoline": "Бензин",
  "energy.ethanol": "Этанол",
  "energy.diesel": "Дизель",
  "energy.cng": "Газ",
  "vehicle.field.connector": "Разъём",
  "vehicle.field.maxChargePower": "Максимальная мощность зарядки",
  "vehicle.field.batteryCurrent": "Текущий заряд батареи",
  "vehicle.field.tankPercent": "Текущий уровень топлива",
  "vehicle.energyRequired": "Выберите хотя бы один источник энергии.",
  'vehicle.panel': 'Профиль автомобиля',
  "vehicle.searchLabel": "Поиск модели автомобиля",
  "vehicle.searchPlaceholder": "Введите марку или модель",
  "vehicle.searchHint": "Выберите модель, чтобы заполнить технические поля.",
  "vehicle.onboardingTitle": "Настройте автомобиль",
  "vehicle.onboardingLead": "Сначала автомобиль. Найдите модель в справочнике или введите данные вручную; профиль определяет запас хода, зарядку и платные дороги.",
  "vehicle.switch": "Сменить автомобиль",
  "vehicle.add": "Добавить автомобиль",
  'vehicle.kindLabel': 'Тип автомобиля',
  'vehicle.kind.electric': 'Электро',
  'vehicle.kind.combustion': 'ДВС',
  'vehicle.kind.hybrid': 'Гибрид',
  'vehicle.field.battery': 'Доступная ёмкость батареи',
  'vehicle.field.referenceConsumption': 'Эталонный расход',
  'vehicle.field.fuelConsumption': 'Расход топлива',
  'vehicle.field.tank': 'Объём бака',
  'vehicle.field.mass': 'Масса',
  'vehicle.field.dragArea': 'Площадь сопротивления',
  'vehicle.field.soc': 'Уровень заряда',
  'vehicle.defaultLabel': 'Мой автомобиль',
  'vehicle.reload': 'Обновить',
  'vehicle.reloadAria': 'Повторно загрузить профиль автомобиля из API',
  'vehicle.save': 'Сохранить профиль',
  'vehicle.saving': 'Сохранение…',
  'vehicle.loadingHint': 'Загрузка сохранённого профиля…',
  'vehicle.offlineHint':
    'Нет сети — изменения сохраняются только на этом устройстве.',
  'vehicle.filledHint':
    'Оставляйте поля пустыми, если они не относятся к этому автомобилю.',
  'vehicle.emptyHint':
    'Профиль автомобиля ещё не сохранён. Заполните поля и сохраните.',
  'vehicle.offlineCached':
    'Нет сети — используется профиль, сохранённый на этом устройстве в {time}.',
  'vehicle.offlineNoProfile':
    'Нет сети — на этом устройстве ещё нет сохранённого профиля автомобиля.',
  'vehicle.apiEmptyCached':
    'В API нет сохранённого профиля. Показан профиль, сохранённый на этом устройстве в {time}. Сохраните, чтобы загрузить его.',
  'vehicle.apiUnreachableCached':
    'API недоступен — используется профиль, сохранённый на этом устройстве в {time}.',
  'vehicle.savedOnDevice':
    'Сохранено на этом устройстве. Подключитесь снова и сохраните, чтобы загрузить в API.',
  'vehicle.saved': 'Профиль автомобиля сохранён.',
  'vehicle.savedOfflineAfterError':
    'API недоступен. Сохранено только на этом устройстве; сохраните снова при подключении, чтобы загрузить.',
  'vehicle.error.number': 'Введите корректное число.',
  'vehicle.error.negative': 'Значение не может быть отрицательным.',
  'vehicle.error.max': 'Значение должно быть не больше {max}.',
  'vehicle.error.socRange': 'Уровень заряда должен быть от 0 до 100.',

  'offline.panel': 'Офлайн и синхронизация',
  'offline.hazardReports': 'Сигналы об опасности',
  'offline.nothingWaiting': 'Ничего не ждёт синхронизации',
  'offline.waiting': 'В очереди: {count}',
  'offline.offlineMap': 'Офлайн-карта',
  'offline.moveMap': 'Переместите карту, чтобы выбрать район.',
  'offline.areaEstimate':
    'Текущий район: до {count} фрагментов (масштаб 11–15, максимум {max}).',
  'offline.downloadingArea': 'Загрузка района…',
  'offline.downloadArea': 'Загрузить видимый район',
  'offline.tilesProgress': '{done}/{total} фрагментов · {size}',
  'offline.storageUsed': 'Использовано хранилища: {used} из {quota}',
  'offline.routeMap': 'Карта маршрута',
  'offline.routeMapDescription':
    'Загружает фрагменты для коридора сохранённого маршрута (масштаб 11–15, до {max} фрагментов).',
  'offline.downloading': 'Загрузка…',
  'offline.downloadRoute': 'Загрузить карту сохранённого маршрута',
  'offline.hazardsState': 'Опасности: {state}',
  'offline.stateNotLoaded': 'Не загружены',
  'offline.noSyncYet': 'Ни один сигнал ещё не синхронизирован',
  'offline.lastSync': 'Последняя синхронизация {time}',
  'offline.syncAria':
    'Синхронизировать отложенные сигналы об опасности',
  'offline.syncing': 'Синхронизация…',
  'offline.syncNow': 'Синхронизировать',
  'offline.cachedDescription':
    'Кэшированные карта, опасности, маршрут и профиль автомобиля.',
  'offline.clearCache': 'Очистить кэш',
  'offline.clearCacheAria': 'Очистить кэшированные данные',
  'offline.pendingKept':
    'Отложенные сигналы об опасности сохранены.',
  'offline.noArea':
    'Переместите карту на район, который нужно сохранить.',
  'offline.planRouteFirst': 'Сначала спланируйте и сохраните маршрут.',
  'offline.cacheUnsupported':
    'Этот браузер не предоставляет Cache API.',
  'offline.areaTooLarge': 'Этот район слишком велик для кэширования.',
  'offline.routeTooShort':
    'Спланируйте маршрут, прежде чем загружать его карту.',
  'offline.downloadCancelled': 'Загрузка отменена.',
  // Offline library: downloads kept on the device and their removal.
  'offline.library.panel': 'Офлайн-библиотека',
  'offline.library.description': 'Загрузки, сохранённые на этом устройстве.',
  'offline.library.total': 'Всего на устройстве: {size}',
  'offline.library.empty': 'Пока ничего не загружено.',
  'offline.library.emptyHint':
    'Загрузите видимую область карты или карту сохранённого маршрута — она появится здесь.',
  'offline.library.listAria': 'Офлайн-материалы на этом устройстве',
  'offline.library.kind.mapArea': 'Область карты',
  'offline.library.kind.route': 'Маршрут',
  'offline.library.kind.hazards': 'Опасности',
  'offline.library.kind.traffic': 'Движение',
  'offline.library.kind.other': 'Другое',
  'offline.library.tiles': '{count} фрагментов',
  'offline.library.lastUsed': 'Последнее использование {relative} · {absolute}',
  'offline.library.delete': 'Удалить',
  'offline.library.deleteAria': 'Удалить {label} из офлайн-библиотеки',
  'offline.library.deleteTitle': 'Удалить {label}?',
  'offline.library.deleteIntro': 'Эти элементы будут удалены с этого устройства:',
  'offline.library.deleteTotal': 'Всего освободится: {size}',
  'offline.library.deleteRoutes': 'Зависимые маршруты также будут удалены:',
  'offline.library.deleteWarnings': 'Предупреждения',
  'offline.library.deleteConfirm': 'Удалить',
  'offline.library.deleting': 'Удаление…',
  'offline.library.closeAria': 'Закрыть подтверждение удаления',
  'offline.library.planFailed':
    'Не удалось определить, что будет удалено. Попробуйте снова.',
  'offline.library.deleted': 'Удалено с этого устройства · освобождено {size}',
  'offline.library.mapNear': 'Карта около {coordinates}',
  'offline.library.routeTo': 'Маршрут до {destination}',
  'offline.library.routeCorridor': 'Карта вдоль маршрута до {destination}',
  'offlineQueue.unavailable': 'IndexedDB недоступен в этом браузере.',
  'offlineQueue.openFailed':
    'Не удалось открыть базу данных офлайн-сигналов.',
  'offlineQueue.blocked':
    'База данных офлайн-сигналов заблокирована другой вкладкой.',
  'offlineQueue.requestFailed':
    'Запрос к офлайн-базе данных завершился ошибкой.',
  'offlineQueue.transactionFailed':
    'Транзакция офлайн-базы данных завершилась ошибкой.',
  'offlineQueue.transactionAborted':
    'Транзакция офлайн-базы данных прервана.',

  'route.panel': 'Маршрут',
  "route.originPlaceholder": "Откуда",
  "route.destinationPlaceholder": "Укажите пункт назначения",
  "route.options": "Параметры маршрута",
  "route.avoidHighways": "Избегать автомагистралей",
  "route.avoidTolls": "Избегать платных дорог",
  "route.avoidFerries": "Избегать паромов",
  "route.avoidUnpaved": "Избегать грунтовых дорог",
  "route.inDevelopment": "В разработке",
  'route.currentLocation': 'Текущее местоположение',
  'route.origin': 'Откуда',
  'route.destination': 'Куда',
  'route.latitude': 'Широта',
  'route.longitude': 'Долгота',
  'route.useCurrentLocation': 'Использовать текущее местоположение',
  'route.useCurrentLocationAria':
    'Использовать последний сигнал GPS как начало маршрута',
  'route.waitingOrigin':
    'Ожидание первого сигнала GPS для определения начала…',
  'route.usingFix': 'Используется последний сигнал GPS от {time}.',
  'route.typeOrigin':
    'Введите начало или запустите отслеживание, чтобы получить сигнал GPS.',
  'route.typeOriginOrFix':
    'Введите начало или используйте последний сигнал GPS от {time}.',
  'route.offline':
    'Нет сети — подключитесь, чтобы спланировать новый маршрут. Последний кэшированный план остаётся видимым ниже.',
  'route.plan': 'Построить маршрут',
  'route.planning': 'Построение маршрута…',
  'route.planningDetail':
    'Маршрут строится, затем оцениваются энергия и остановки для зарядки…',
  'route.showingCachedSuffix':
    'Показан кэшированный маршрут, сохранённый {time}.',
  'route.offlineCached':
    'Нет сети — показан план, сохранённый на этом устройстве: {time}. Энергия и зарядка офлайн не пересчитываются.',
  'route.planned': 'Построенный маршрут',
  'route.clear': 'Очистить маршрут',
  'route.clearAria': 'Очистить построенный маршрут',
  'route.avgSpeed': 'Средняя скорость',
  'route.lessThanMinute': '< 1 мин',
  'route.energy': 'Энергия маршрута',
  'route.estimateUnavailable':
    'Оценка энергии для этого маршрута недоступна.',
  'route.socAfter': 'Заряд по прибытии',
  'route.noAltitude':
    'Маршрутизатор не вернул высоту, поэтому оценка энергии предполагает ровную дорогу.',
  'route.socHint':
    'Заряд по прибытии доступен для электромобилей с сохранённой ёмкостью батареи и уровнем заряда.',
  'route.chargingPlan': 'План зарядки',
  'route.chargingNeedsEstimate':
    'Для остановок зарядки нужна оценка энергии маршрута.',
  'route.chargingUnavailable':
    'Для этого маршрута нет плана зарядки.',
  'route.chargingNotNeeded':
    'Зарядка не нужна — маршрут укладывается в текущий запас хода.',
  "route.tolls": "Платные дороги",
  "route.tollPlazas": "пунктов оплаты",
  "route.tollUnknown": "уточняется",
  "route.tollUnknownHint": "цена уточняется",
  'route.chargingInfeasible':
    'Невозможно при текущем уровне заряда, резерве и станциях на этом маршруте.',
  'route.chargeStop': 'Зарядка {duration} · батарея {arrival} → {departure}',
  'route.totalChargeTime': 'Общее время зарядки: {duration}.',
  'route.footer':
    'Маршрут, энергия и зарядка рассчитываются API Pekwaab. В офлайн-режиме показан последний кэшированный план с отметкой времени.',
  'route.cachedSaved': 'Кэшированный результат сохранён: {time}',
  'route.liveFetched': 'Актуальный результат получен в {time}',
  'route.tooShort':
    'Маршрут слишком короткий для оценки энергии.',
  'route.chargingElectricOnly':
    'Планирование зарядки доступно только для электромобилей.',
  'route.chargingProfile':
    'Сохраните профиль автомобиля, чтобы планировать остановки для зарядки.',
  'route.estimateProfile':
    'Сохраните профиль автомобиля, чтобы оценить энергию этого маршрута.',
  'route.field.originLat': 'широта начала',
  'route.field.originLon': 'долгота начала',
  'route.field.destinationLat': 'широта назначения',
  'route.field.destinationLon': 'долгота назначения',
  'route.error.required': 'Введите значение поля «{field}».',
  'route.error.number': 'Введите корректное число в поле «{field}».',
  'route.error.range':
    'Значение поля «{field}» должно быть от {min} до {max}.',

  'unit.wh': 'Вт·ч',
  'unit.kwh': 'кВт·ч',
  'unit.whPerKm': 'Вт·ч/км',
  'unit.liters': 'л',
  'unit.litersPer100Km': 'л/100 км',
  'unit.kg': 'кг',
  'unit.squareMeters': 'м²',
  'unit.percent': '%',

  'app.synced.one':
    'Синхронизирован {count} отложенный сигнал об опасности.',
  'app.synced.few':
    'Синхронизировано {count} отложенных сигнала об опасности.',
  'app.synced.many':
    'Синхронизировано {count} отложенных сигналов об опасности.',
  'app.synced.other':
    'Синхронизировано {count} отложенного сигнала об опасности.',
  'hazards.count.one': '{count} опасность в зоне видимости',
  'hazards.count.few': '{count} опасности в зоне видимости',
  'hazards.count.many': '{count} опасностей в зоне видимости',
  'hazards.count.other': '{count} опасности в зоне видимости',
  'offline.failedReports.one':
    '{count} сигнал остановлен после {attempts} попыток. Нажмите «Синхронизировать», чтобы повторить вручную.',
  'offline.failedReports.few':
    '{count} сигнала остановлены после {attempts} попыток. Нажмите «Синхронизировать», чтобы повторить вручную.',
  'offline.failedReports.many':
    '{count} сигналов остановлено после {attempts} попыток. Нажмите «Синхронизировать», чтобы повторить вручную.',
  'offline.failedReports.other':
    '{count} сигнала остановлено после {attempts} попыток. Нажмите «Синхронизировать», чтобы повторить вручную.',
  'route.steps': 'Маршрут',
  'route.step.depart': 'Выезд',
  'route.step.arrive': 'Прибытие в пункт назначения',
  'route.step.continue': 'Продолжайте',
  'route.step.turn': 'Поверните',
  'route.step.merge': 'Вливайтесь',
  'route.step.fork': 'Держитесь на развилке',
  'route.step.roundabout': 'Въезжайте на круговое движение',
  'route.step.ramp': 'Съезжайте по пандусу',
  'route.step.newName': 'Продолжайте',
  'route.step.unknown': 'Продолжайте',
  'route.direction.left': 'налево',
  'route.direction.right': 'направо',
  'route.direction.slightLeft': 'плавно налево',
  'route.direction.slightRight': 'плавно направо',
  'route.direction.sharpLeft': 'резко налево',
  'route.direction.sharpRight': 'резко направо',
  'route.direction.straight': 'прямо',
  'route.direction.uTurn': 'разворот',
  'route.step.onto': 'на {road}',
  'route.step.none': 'На этом маршруте нет указаний поворотов.',
  'alerts.ahead': '{kind} впереди · {distance}',
  'alerts.mute': 'Отключить предупреждения об опасности',
  'alerts.unmute': 'Включить предупреждения об опасности',
  'alerts.aria': 'Предупреждение об опасности',
  'upcoming.title': 'Следующие остановки',
  'upcoming.fuel': 'Заправка',
  'upcoming.charging': 'Зарядка',
  'upcoming.lodging': 'Ночлег',
  'upcoming.food': 'Еда',
  'upcoming.restroom': 'Туалет',
  'upcoming.planned': 'Запланированная остановка',
  'upcoming.empty': 'На этом маршруте остановок не найдено.',
  'upcoming.add': 'Добавить {name} как следующую остановку',
  'upcoming.added': '{name} теперь ваша следующая остановка.',
  'common.loading': 'Загрузка…',
  'map.locationUnavailable': 'Местоположение недоступно',
  'map.locationDeniedHelp': 'Геолокация заблокирована для этого сайта. Откройте настройки сайта (значок замка) → Геолокация → Разрешить и повторите попытку.',
  'map.locationWaiting': 'Ожидание сигнала GPS…',
  'map.locationAria': 'Показать моё местоположение или объяснить, почему оно недоступно',
  'map.tryAgain': 'Повторить',
  'map.close': 'Закрыть',
  'p2p.peers': '{count} водителей рядом',
  'p2p.aria': 'Сеть между автомобилями',
  'bookmarks.title': 'Сохранённые места',
  'bookmarks.save': 'Сохранить текущее место',
  'bookmarks.empty': 'Пока нет сохранённых мест.',
  'bookmarks.delete': 'Удалить {name}',
  'bookmarks.saved': '{name} сохранено.',
  'bookmarks.needFix': 'Ожидание сигнала GPS, чтобы сохранить это место.',
  'bookmarks.syncError': 'Сохранено локально; синхронизируется при подключении.',
  'bookmarks.defaultName': 'Сохранённое место',
} satisfies LocaleMessages;

export default ru;

