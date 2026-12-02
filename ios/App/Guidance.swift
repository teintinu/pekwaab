import AVFoundation
import Combine
import Foundation
import PekwaabClient

// MARK: - Localized step presentation

/// Display helpers for turn-by-turn steps.
///
/// The API sends a canonical `maneuver` + `modifier` + `road_name`, not prose. The app therefore
/// builds the visible and spoken instruction from localized maneuver labels and the road name, so it
/// follows the language picked in Settings instead of the backend's wording.
extension RouteStep {
  /// Localized maneuver label, for example "Turn right" or "Keep left".
  @MainActor
  var localizedManeuverTitle: String {
    switch maneuver {
    case .depart:
      return AppLocalization.string("Start driving")
    case .turn:
      switch modifier {
      case .left:
        return AppLocalization.string("Turn left")
      case .right:
        return AppLocalization.string("Turn right")
      case .slightLeft:
        return AppLocalization.string("Turn slightly left")
      case .slightRight:
        return AppLocalization.string("Turn slightly right")
      case .sharpLeft:
        return AppLocalization.string("Turn sharply left")
      case .sharpRight:
        return AppLocalization.string("Turn sharply right")
      case .uTurn:
        return AppLocalization.string("Turn around")
      case .straight, .none:
        return AppLocalization.string("Continue")
      }
    case .continueRoute:
      switch modifier {
      case .left, .slightLeft, .sharpLeft:
        return AppLocalization.string("Keep left")
      case .right, .slightRight, .sharpRight:
        return AppLocalization.string("Keep right")
      case .uTurn:
        return AppLocalization.string("Turn around")
      case .straight, .none:
        return AppLocalization.string("Continue straight")
      }
    case .newName:
      return AppLocalization.string("Continue")
    case .merge:
      switch modifier {
      case .left, .slightLeft, .sharpLeft:
        return AppLocalization.string("Merge left")
      case .right, .slightRight, .sharpRight:
        return AppLocalization.string("Merge right")
      case .uTurn, .straight, .none:
        return AppLocalization.string("Merge")
      }
    case .fork:
      switch modifier {
      case .right, .slightRight, .sharpRight:
        return AppLocalization.string("Keep right")
      case .uTurn, .straight, .none:
        return AppLocalization.string("Continue")
      case .left, .slightLeft, .sharpLeft:
        return AppLocalization.string("Keep left")
      }
    case .roundabout:
      return AppLocalization.string("Roundabout")
    case .ramp:
      return AppLocalization.string("Take the ramp")
    case .arrive:
      return AppLocalization.string("Arrive at your destination")
    case .unknown:
      return AppLocalization.string("Follow the road")
    }
  }

  /// Full localized instruction including the road name when the API provides one.
  @MainActor
  var localizedInstruction: String {
    guard maneuver != .arrive,
          let road = roadName?.trimmingCharacters(in: .whitespacesAndNewlines),
          !road.isEmpty
    else {
      return localizedManeuverTitle
    }
    return AppLocalization.string("\(localizedManeuverTitle) on \(road)")
  }

  /// SF Symbol used in the steps list and the current-step banner.
  var symbolName: String {
    switch maneuver {
    case .depart:
      return "location.north.fill"
    case .turn:
      switch modifier {
      case .left, .slightLeft, .sharpLeft:
        return "arrow.turn.up.left"
      case .right, .slightRight, .sharpRight:
        return "arrow.turn.up.right"
      case .uTurn:
        return "arrow.uturn.left"
      case .straight, .none:
        return "arrow.up"
      }
    case .continueRoute, .newName:
      return "arrow.up"
    case .merge:
      return "arrow.merge"
    case .fork:
      return "arrow.triangle.branch"
    case .roundabout:
      return "arrow.triangle.2.circlepath"
    case .ramp:
      return "arrow.up.right"
    case .arrive:
      return "flag.checkered"
    case .unknown:
      return "arrow.up"
    }
  }

  /// Free-form provider text, used only when the maneuver itself is unknown to this client.
  var providerDetail: String? {
    let value = instruction.trimmingCharacters(in: .whitespacesAndNewlines)
    guard maneuver == .unknown, !value.isEmpty else { return nil }
    return value
  }
}

// MARK: - Spoken guidance

/// Speaks the announcements produced by ``RouteGuidance`` with `AVSpeechSynthesizer`.
///
/// The speaker owns the audio session and the speech synthesizer only; navigation math stays in the
/// pure `RouteGuidance` value. The selected UI language chooses the voice through
/// `AVSpeechSynthesisVoice(language:)`, and the text is localized through ``AppLocalization``.
///
/// Audio policy: `.ambient` keeps other audio playing, `.duckOthers` lowers it while an announcement
/// plays, and the session is deactivated as soon as the speech queue empties (and on stop), so music
/// returns to full volume instead of staying ducked. Interruptions stop the current utterance; when
/// the system says the app should resume, the session is reactivated for the next announcement.
@MainActor
final class GuidanceSpeaker: ObservableObject {
  @Published private(set) var isActive = false
  @Published private(set) var currentStepIndex: Int?
  /// A localized transient message (interruption or unavailable audio), shown by the Route screen.
  @Published private(set) var statusMessage: String?

  private let synthesizer = AVSpeechSynthesizer()
  private let speechDelegate = SpeechDelegate()
  private var cancellables: Set<AnyCancellable> = []
  private var route: Route?
  private var guidance: RouteGuidance?
  private var spokenAnnouncements: Set<RouteGuidance.Announcement> = []
  private var sessionIsActive = false

  init() {
    synthesizer.delegate = speechDelegate
    speechDelegate.onFinish = { [weak self] in
      Task { @MainActor in
        self?.speechDidFinish()
      }
    }
    configureAudioSession()
    observeInterruptions()
  }

  // MARK: - Lifecycle

  /// Starts (or restarts) guidance for `route`. The first fix, when supplied, immediately produces
  /// the guidance-start announcement.
  func start(route: Route, location: GeoPoint?) {
    guard !route.steps.isEmpty else {
      stop()
      statusMessage = AppLocalization.string("No turn-by-turn steps are available for this route.")
      return
    }

    synthesizer.stopSpeaking(at: .immediate)
    spokenAnnouncements.removeAll()
    self.route = route
    self.guidance = RouteGuidance(route: route)
    isActive = true
    currentStepIndex = nil
    statusMessage = nil

    if let location {
      update(location: location)
    }
  }

  /// Stops speech, clears the session and releases the audio session. Safe to call repeatedly.
  func stop() {
    synthesizer.stopSpeaking(at: .immediate)
    isActive = false
    currentStepIndex = nil
    route = nil
    guidance = nil
    spokenAnnouncements.removeAll()
    statusMessage = nil
    deactivateSession()
  }

  /// Feeds one location fix to the pure guidance engine and speaks any new announcement.
  func update(location: GeoPoint) {
    guard isActive, var guidance, let route else { return }

    let progress = guidance.progress(at: location)
    let announcements = guidance.announcements(at: location)
    self.guidance = guidance
    currentStepIndex = progress.currentStepIndex

    for announcement in announcements where spokenAnnouncements.insert(announcement).inserted {
      speak(announcement, route: route)
    }
  }

  // MARK: - Speech

  private func speak(_ announcement: RouteGuidance.Announcement, route: Route) {
    guard let text = spokenText(for: announcement, route: route) else { return }
    activateSession()

    let utterance = AVSpeechUtterance(string: text)
    utterance.voice = voiceForSelectedLanguage()
    utterance.rate = AVSpeechUtteranceDefaultSpeechRate
    utterance.postUtteranceDelay = 0.08
    synthesizer.speak(utterance)
  }

  private func spokenText(for announcement: RouteGuidance.Announcement, route: Route) -> String? {
    switch announcement {
    case .guidanceStarted(let index), .stepChanged(let index):
      return step(at: index, in: route)?.localizedInstruction
    case .approachingTurn(let index, let distance):
      guard let step = step(at: index, in: route) else { return nil }
      let distanceText = PekwaabFormat.distance(distance)
      return AppLocalization.string("In \(distanceText), \(step.localizedInstruction)")
    case .arrived:
      return AppLocalization.string("You have arrived at your destination.")
    }
  }

  private func step(at index: Int, in route: Route) -> RouteStep? {
    guard route.steps.indices.contains(index) else { return nil }
    return route.steps[index]
  }

  private func voiceForSelectedLanguage() -> AVSpeechSynthesisVoice? {
    let language = AppLocalization.language
    if let voice = AVSpeechSynthesisVoice(language: language.rawValue) {
      return voice
    }
    // `zh-Hans` and regional identifiers are not always installed as-is; the base code is the
    // documented fallback and still speaks the selected language.
    if let baseCode = language.locale.language.languageCode?.identifier,
       let voice = AVSpeechSynthesisVoice(language: baseCode)
    {
      return voice
    }
    return nil
  }

  // MARK: - Audio session

  private func configureAudioSession() {
    let session = AVAudioSession.sharedInstance()
    do {
      // Ambient audio never interrupts other apps; ducking makes the announcement audible over
      // music or a podcast and is only valid with the default mode.
      try session.setCategory(.ambient, mode: .default, options: [.duckOthers])
    } catch {
      // Ducking is a nicety: if the system rejects it, mix with other audio without ducking.
      try? session.setCategory(.ambient, mode: .default, options: [])
    }
  }

  private func activateSession() {
    guard !sessionIsActive else { return }
    do {
      try AVAudioSession.sharedInstance().setActive(true)
      sessionIsActive = true
    } catch {
      statusMessage = AppLocalization.string("Spoken guidance is unavailable right now.")
    }
  }

  private func deactivateSession() {
    guard sessionIsActive else { return }
    sessionIsActive = false
    try? AVAudioSession.sharedInstance().setActive(false, options: [.notifyOthersOnDeactivation])
  }

  /// Called by the synthesizer when the queue drains. Deactivating here restores other audio that
  /// was ducked for the announcement.
  private func speechDidFinish() {
    guard !synthesizer.isSpeaking else { return }
    deactivateSession()
  }

  // MARK: - Interruptions

  private func observeInterruptions() {
    NotificationCenter.default.publisher(for: AVAudioSession.interruptionNotification)
      .sink { [weak self] notification in
        let rawType = (notification.userInfo?[AVAudioSessionInterruptionTypeKey] as? NSNumber)?
          .uintValue
        let rawOptions = (notification.userInfo?[AVAudioSessionInterruptionOptionKey] as? NSNumber)?
          .uintValue
        let type = rawType.flatMap(AVAudioSession.InterruptionType.init(rawValue:))
        let options = AVAudioSession.InterruptionOptions(rawValue: rawOptions ?? 0)
        Task { @MainActor [weak self] in
          self?.handleInterruption(type: type, options: options)
        }
      }
      .store(in: &cancellables)
  }

  private func handleInterruption(
    type: AVAudioSession.InterruptionType?,
    options: AVAudioSession.InterruptionOptions
  ) {
    guard isActive else { return }
    switch type {
    case .began:
      synthesizer.stopSpeaking(at: .immediate)
      sessionIsActive = false
      statusMessage = AppLocalization.string("Guidance paused by an audio interruption.")
    case .ended:
      if options.contains(.shouldResume) {
        statusMessage = nil
        activateSession()
      } else {
        // The other app keeps the audio route; end the session instead of speaking into nothing.
        stop()
        statusMessage = AppLocalization.string("Guidance paused by an audio interruption.")
      }
    case .none:
      break
    @unknown default:
      break
    }
  }
}

/// Speaks on the synthesizer's callback thread and forwards completion to the main actor.
///
/// `AVSpeechSynthesizerDelegate` is annotated `NS_SWIFT_SENDABLE`, so the proxy is explicitly
/// `@unchecked Sendable`; `onFinish` only schedules a main-actor task.
private final class SpeechDelegate: NSObject, AVSpeechSynthesizerDelegate, @unchecked Sendable {
  var onFinish: (@Sendable () -> Void)?

  func speechSynthesizer(
    _ synthesizer: AVSpeechSynthesizer,
    didFinish utterance: AVSpeechUtterance
  ) {
    onFinish?()
  }

  func speechSynthesizer(
    _ synthesizer: AVSpeechSynthesizer,
    didCancel utterance: AVSpeechUtterance
  ) {
    onFinish?()
  }
}
