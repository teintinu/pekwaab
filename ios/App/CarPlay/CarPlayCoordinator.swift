import CarPlay
import PekwaabClient
import UIKit

/// CarPlay map template: start/stop, report pothole, and a live trip status screen.
///
/// The map itself is system-rendered (`CPMapTemplate`); no custom map drawing is needed.
@MainActor
final class CarPlayCoordinator: NSObject {
  private let interfaceController: CPInterfaceController
  private let state: AppState

  private let mapTemplate = CPMapTemplate()
  private let statusTemplate: CPInformationTemplate
  private var refreshTask: Task<Void, Never>?
  private var lastStatusSignature = ""

  private lazy var startStopBarButton = CPBarButton(title: "Start") { [weak self] _ in
    self?.toggleTracking()
  }
  private lazy var reportBarButton = CPBarButton(title: "Report") { [weak self] _ in
    self?.reportPothole()
  }
  private lazy var statusBarButton = CPBarButton(title: "Trip") { [weak self] _ in
    self?.showStatus()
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

  init(interfaceController: CPInterfaceController, state: AppState) {
    self.interfaceController = interfaceController
    self.state = state
    self.statusTemplate = CPInformationTemplate(
      title: "Pekwaab trip",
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
    mapTemplate.trailingNavigationBarButtons = [reportBarButton, statusBarButton]
    mapTemplate.mapButtons = [startStopMapButton, statusMapButton, reportMapButton]

    refresh()
    interfaceController.setRootTemplate(mapTemplate, animated: false, completion: nil)

    refreshTask = Task { @MainActor [weak self] in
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
  }

  private func updateControls() {
    let startStopTitle = state.isTracking ? "Stop" : "Start"
    if startStopBarButton.title != startStopTitle {
      startStopBarButton.title = startStopTitle
    }

    let imageName = state.isTracking ? "stop.fill" : "play.fill"
    startStopMapButton.image = UIImage(systemName: imageName)
    startStopMapButton.focusedImage = UIImage(systemName: imageName)

    let statusTitle = statusButtonTitle()
    if statusBarButton.title != statusTitle {
      statusBarButton.title = statusTitle
    }
  }

  private func statusButtonTitle() -> String {
    if state.isTracking {
      let speed = Int(state.speedKmh.rounded())
      if state.pendingReportCount > 0 {
        return "\(speed) km/h · \(state.pendingReportCount) queued"
      }
      return "\(speed) km/h · \(state.hazards.count) hazards"
    }
    if state.pendingReportCount > 0 {
      return "\(state.pendingReportCount) queued"
    }
    return state.isOnline ? "Trip" : "Offline"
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
      state.isTracking ? "tracking" : "idle",
    ].joined(separator: "|")
    guard signature != lastStatusSignature else { return }
    lastStatusSignature = signature

    statusTemplate.items = [
      CPInformationItem(title: "Speed", detail: speed),
      CPInformationItem(title: "Distance", detail: distance),
      CPInformationItem(title: energy.title, detail: energyDetail),
      CPInformationItem(title: "Hazards nearby", detail: hazards),
      CPInformationItem(title: "Queued reports", detail: pending),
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
