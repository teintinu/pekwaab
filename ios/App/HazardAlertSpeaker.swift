import AVFoundation
import Foundation

/// Speaks proximity hazard alerts with `AVSpeechSynthesizer`.
///
/// Deliberately separate from ``GuidanceSpeaker``: alerts belong to the Drive screen and can run
/// with no route planned. Speech is best effort — a busy audio route or a missing voice must never
/// interrupt tracking — so every audio-session failure is ignored.
@MainActor
final class HazardAlertSpeaker {
  private let synthesizer = AVSpeechSynthesizer()
  private let speechDelegate = AlertSpeechDelegate()
  private var sessionIsActive = false

  init() {
    synthesizer.delegate = speechDelegate
    speechDelegate.onFinish = { [weak self] in
      Task { @MainActor in
        self?.speechDidFinish()
      }
    }
  }

  func announce(_ text: String) {
    guard !text.isEmpty else { return }
    activateSession()

    let utterance = AVSpeechUtterance(string: text)
    utterance.voice = voiceForSelectedLanguage()
    utterance.rate = AVSpeechUtteranceDefaultSpeechRate
    synthesizer.speak(utterance)
  }

  func stop() {
    synthesizer.stopSpeaking(at: .immediate)
    deactivateSession()
  }

  private func activateSession() {
    let session = AVAudioSession.sharedInstance()
    do {
      // Same policy as guidance: keep other audio playing, duck it only while the alert speaks.
      // Reactivate every time because another speaker (or the system) may have deactivated the
      // shared session since the previous alert.
      try session.setCategory(.ambient, mode: .default, options: [.duckOthers])
      try session.setActive(true)
      sessionIsActive = true
    } catch {
      // Best effort: the alert stays visible (and announced once) even when audio is unavailable.
    }
  }

  private func deactivateSession() {
    guard sessionIsActive else { return }
    sessionIsActive = false
    try? AVAudioSession.sharedInstance().setActive(false, options: [.notifyOthersOnDeactivation])
  }

  private func speechDidFinish() {
    guard !synthesizer.isSpeaking else { return }
    deactivateSession()
  }

  private func voiceForSelectedLanguage() -> AVSpeechSynthesisVoice? {
    let language = AppLocalization.language
    if let voice = AVSpeechSynthesisVoice(language: language.rawValue) {
      return voice
    }
    if let baseCode = language.locale.language.languageCode?.identifier,
       let voice = AVSpeechSynthesisVoice(language: baseCode)
    {
      return voice
    }
    return nil
  }
}

/// Forwards synthesizer callbacks to the main actor. The delegate protocol is annotated
/// `NS_SWIFT_SENDABLE`, so the proxy is explicitly `@unchecked Sendable`.
private final class AlertSpeechDelegate: NSObject, AVSpeechSynthesizerDelegate, @unchecked Sendable {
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
