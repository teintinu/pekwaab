import CarPlay
import PekwaabClient
import UIKit

/// CarPlay map template: start/stop, report pothole, a live trip status screen and the planned
/// route summary (distance, ETA and charging stops) restored from the shared offline snapshot.
///
/// The map itself is system-rendered (`CPMapTemplate`); no custom map drawing is needed.
@MainActor
final class CarPlayCoordinator: NSObject {
  private let interfaceController: CPInterfaceController
  private let state: AppState
  private let planner: RoutePlanner

  private let mapTemplate = CPMapTemplate()
  private let statusTemplate: CPInformationTemplate
  private let routeTemplate: CPInformationTemplate
  private var refreshTask: Task<Void, Never>?
  private var lastStatusSignature = ""
  private var lastRouteSignature = ""

  private lazy var startStopBarButton = CPBarButton(title: "Start") { [weak self] _ in
    self?.toggleTracking()
  }
  private lazy var reportBarButton = CPBarButton(title: "Report") { [weak self] _ in
    self?.reportPothole()
  }
  private lazy var routeBarButton = CPBarButton(title: "Route") { [weak self] _ in
    self?.showRoute()
  }

  private lazy var startStopMapButton: CPMapButton = {
    let button = CPMapButton { [weak self] _ in self?.toggleTracking() }
    button.image = UIImage(systemName: "play.fill")
    button.focusedImage = UIImage(systemName: "play.fill")
    return button
  }()

  private lazy var statusMapButton: CPMapButton = {
    let button = CPMapButton { [weak self] _ in self?.showStatus() }
    button.image = UIImage(systemName: "speedometer")
    button.focusedImage = UIImage(systemName: "speedometer")
    return button
  }()

  private lazy var reportMapButton: CPMapButton = {
    let button = CPMapButton { [weak self] _ in self?.reportPothole() }
    button.image = UIImage(systemName: "exclamationmark.triangle.fill")
    button.focusedImage = UIImage(systemName: "exclamationmark.triangle.fill")
    return button
  }()

  private lazy var routeMapButton: CPMapButton = {
    let button = CPMapButton { [weak self] _ in self?.showRoute() }
    button.image = UIImage(systemName: "arrow.triangle.turn.up.right.diamond.fill")
    button.focusedImage = UIImage(systemName: "arrow.triangle.turn.up.right.diamond.fill")
    return button
  }()

  init(interfaceController: CPInterfaceController, state: AppState, planner: RoutePlanner) {
    self.interfaceController = interfaceController
    self.state = state
    self.planner = planner
    self.statusTemplate = CPInformationTemplate(
      title: "Pekwaab trip",
      layout: .twoColumn,
      items: [],
      actions: []
    )
    self.routeTemplate = CPInformationTemplate(
      title: "Planned route",
      layout: .twoColumn,
      items: [],
      actions: []
    )
    super.init()
    interfaceController.delegate = self
    mapTemplate.automaticallyHidesNavigationBar = false
    mapTemplate.hidesButtonsWithNavigationBar = false
  }

  func start() {
    mapTemplate.leadingNavigationBarButtons = [startStopBarButton]
    mapTemplate.trailingNavigationBarButtons = [reportBarButton, routeBarButton]
    mapTemplate.mapButtons = [
      startStopMapButton, statusMapButton, reportMapButton, routeMapButton,
    ]

    refresh()
    interfaceController.setRootTemplate(mapTemplate, animated: false, completion: nil)

    refreshTask = Task { @MainActor [weak self] in
      await self?.planner.restoreIfNeeded()
      while !Task.isCancelled {
        self?.refresh()
        do {
          try await Task.sleep(for: .seconds(1))
        } catch {
          return
        }
      }
    }
  }

  func stop() {
    refreshTask?.cancel()
    refreshTask = nil
  }

  private func refresh() {
    updateControls()
    updateStatusTemplate()
    updateRouteTemplate()
  }

  private func updateControls() {
    let startStopTitle = state.isTracking ? "Stop" : "Start"
    if startStopBarButton.title != startStopTitle {
      startStopBarButton.title = startStopTitle
    }

    let imageName = state.isTracking ? "stop.fill" : "play.fill"
    startStopMapButton.image = UIImage(systemName: imageName)
    startStopMapButton.focusedImage = UIImage(systemName: imageName)

    let routeTitle = planner.route.map { "Route · \(PekwaabFormat.duration($0.durationS))" } ?? "Route"
    if routeBarButton.title != routeTitle {
      routeBarButton.title = routeTitle
    }
  }

  /// Live data becomes cached data as soon as connectivity is lost.
  private var routeIsCached: Bool {
    planner.isCached || (!state.isOnline && planner.route != nil)
  }

  /// Short route line shown in the trip list and the planned-route list.
  private var routeSummary: String {
    guard let line = planner.summaryLine else { return "None" }
    return routeIsCached ? "\(line) (cached)" : line
  }

  private var chargingSummary: String {
    guard let plan = planner.chargingPlan else {
      return "—"
    }
    if !plan.feasible {
      return "Not feasible"
    }
    if plan.stops.isEmpty {
      return "None needed"
    }
    return "\(plan.stops.count) · \(PekwaabFormat.duration(plan.totalChargeMinutes * 60))"
  }

  private func updateStatusTemplate() {
    let speed = "\(Int(state.speedKmh.rounded())) km/h"
    let distance = PekwaabFormat.distance(state.distanceM)
    let energy = PekwaabFormat.energyMetric(state.estimate)
    let energyDetail: String
    if state.estimate == nil {
      energyDetail = "—"
    } else if state.estimateIsCached {
      energyDetail = "\(energy.value) (cached)"
    } else {
      energyDetail = energy.value
    }
    let hazards = state.hazardsIsCached
      ? "\(state.hazards.count) (cached)"
      : "\(state.hazards.count)"
    let pending = state.exhaustedReportCount > 0
      ? "\(state.pendingReportCount) (\(state.exhaustedReportCount) at limit)"
      : "\(state.pendingReportCount)"
    let network = state.isOnline ? "Online" : "Offline — cached"

    let signature = [
      speed, distance, energy.title, energyDetail, hazards, pending, network,
      state.isTracking ? "tracking" : "idle", routeSummary, chargingSummary,
    ].joined(separator: "|")
    guard signature != lastStatusSignature else { return }
    lastStatusSignature = signature

    statusTemplate.items = [
      CPInformationItem(title: "Speed", detail: speed),
      CPInformationItem(title: "Distance", detail: distance),
      CPInformationItem(title: energy.title, detail: energyDetail),
      CPInformationItem(title: "Hazards nearby", detail: hazards),
      CPInformationItem(title: "Queued reports", detail: pending),
      CPInformationItem(title: "Route", detail: routeSummary),
      CPInformationItem(title: "Charging stops", detail: chargingSummary),
      CPInformationItem(title: "Network", detail: network),
    ]

    statusTemplate.actions = [
      CPTextButton(
        title: state.isTracking ? "Stop trip" : "Start trip",
        textStyle: .normal
      ) { [weak self] _ in
        self?.toggleTracking()
      },
      CPTextButton(title: "Report pothole", textStyle: .normal) { [weak self] _ in
        self?.reportPothole()
      },
    ]
  }

  private func showStatus() {
    updateStatusTemplate()
    if let top = interfaceController.topTemplate, top === statusTemplate {
      return
    }
    interfaceController.pushTemplate(statusTemplate, animated: true, completion: nil)
  }

  /// Builds and shows the planned-route list. It reads the same `RoutePlanner` state as the app,
  /// so a cached route restored offline is shown with its saved time.
  private func updateRouteTemplate() {
    let signature = [
      planner.destination?.name ?? "none",
      routeSummary,
      chargingSummary,
      PekwaabFormat.energyMetric(planner.estimate).value,
      PekwaabFormat.percent(planner.estimate?.socAfterPercent),
      routeIsCached ? "cached" : "live",
      PekwaabFormat.time(planner.savedAt),
      planner.trafficIsCached ? "traffic-cached" : "traffic-live",
    ].joined(separator: "|")
    guard signature != lastRouteSignature else { return }
    lastRouteSignature = signature

    guard planner.route != nil else {
      routeTemplate.items = [
        CPInformationItem(
          title: "Route",
          detail: "No route planned. Plan one in the Pekwaab app; it stays available offline."
        )
      ]
      routeTemplate.actions = []
      return
    }

    let energy = PekwaabFormat.energyMetric(planner.estimate)
    let freshness = routeIsCached
      ? "Cached \(PekwaabFormat.time(planner.savedAt))"
      : "Updated \(PekwaabFormat.time(planner.savedAt))"
    let eta = planner.etaDate.map { PekwaabFormat.time($0) } ?? "—"

    var items = [
      CPInformationItem(title: "Destination", detail: planner.destination?.name ?? "—"),
      CPInformationItem(title: "Distance", detail: PekwaabFormat.distance(planner.route?.distanceM ?? 0)),
      CPInformationItem(
        title: "Duration",
        detail: PekwaabFormat.duration(planner.route?.durationS ?? 0)
      ),
      CPInformationItem(title: "ETA", detail: eta),
      CPInformationItem(title: "Charging stops", detail: chargingSummary),
      CPInformationItem(title: energy.title, detail: energy.value),
      CPInformationItem(
        title: "SoC after",
        detail: PekwaabFormat.percent(planner.estimate?.socAfterPercent)
      ),
      CPInformationItem(title: "Plan", detail: freshness),
    ]

    // CPInformationTemplate shows at most 10 items; the first eight are the route summary.
    for stop in planner.chargingStops.prefix(2) {
      items.append(
        CPInformationItem(
          title: stop.station.name,
          detail: "\(PekwaabFormat.distance(stop.atDistanceM)) · "
            + "\(Int(stop.chargeMinutes.rounded())) min · "
            + "\(PekwaabFormat.percent(stop.arrivalSocPercent)) → "
            + "\(PekwaabFormat.percent(stop.departureSocPercent)) SoC"
        )
      )
    }
    routeTemplate.items = items

    routeTemplate.actions = [
      CPTextButton(title: "Clear route", textStyle: .normal) { [weak self] _ in
        Task { @MainActor [weak self] in
          guard let self else { return }
          await self.planner.clear()
          self.refresh()
          if let top = self.interfaceController.topTemplate, top === self.routeTemplate {
            self.interfaceController.popTemplate(animated: true, completion: nil)
          }
        }
      }
    ]
  }

  private func showRoute() {
    updateRouteTemplate()
    if let top = interfaceController.topTemplate, top === routeTemplate {
      return
    }
    interfaceController.pushTemplate(routeTemplate, animated: true, completion: nil)
  }

  private func toggleTracking() {
    if state.isTracking {
      state.stopTracking()
    } else {
      state.startTracking()
    }
    refresh()
  }

  private func reportPothole() {
    Task { @MainActor [weak self] in
      guard let self else { return }
      let accepted = await self.state.reportHazard(kind: .pothole)
      self.refresh()

      if !accepted {
        self.showAlert(
          title: "Could not report pothole",
          message: self.state.hazardsError ?? "Check the backend URL in Settings."
        )
      } else if self.state.pendingReportCount > 0 {
        self.showAlert(
          title: "Pothole saved for retry",
          message: "It will upload when the backend is reachable."
        )
      }
    }
  }

  private func showAlert(title: String, message: String) {
    let detail = CPInformationTemplate(
      title: title,
      layout: .leading,
      items: [CPInformationItem(title: nil, detail: message)],
      actions: [
        CPTextButton(title: "OK", textStyle: .confirm) { [weak self] _ in
          self?.interfaceController.popTemplate(animated: true, completion: nil)
        }
      ]
    )
    interfaceController.pushTemplate(detail, animated: true, completion: nil)
  }
}

extension CarPlayCoordinator: CPInterfaceControllerDelegate {}
