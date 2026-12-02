import Combine
import Foundation
import PekwaabClient

/// Persists the user's language choice and resolves the language actually displayed.
///
/// `selection == nil` means "follow the system language". The stored raw value is an
/// ``AppLanguage`` code; an unsupported value is ignored and resolution falls back to the system
/// preferences and then to English.
@MainActor
final class LanguageStore: ObservableObject {
  static let shared = LanguageStore()

  /// `UserDefaults` key shared by the SwiftUI app and CarPlay.
  static let storageKey = "pekwaab.language"

  /// `nil` follows the system language.
  @Published private(set) var selection: AppLanguage?

  /// Changes on every language change so the root view can be rebuilt and CarPlay can refresh.
  @Published private(set) var reloadToken = UUID()

  private let defaults: UserDefaults

  init(defaults: UserDefaults = .standard) {
    self.defaults = defaults
    self.selection = defaults
      .string(forKey: Self.storageKey)
      .flatMap(AppLanguage.init(rawValue:))
  }

  /// The language to display: the stored choice, then the system language, then English.
  var resolvedLanguage: AppLanguage {
    AppLanguage.resolve(stored: selection, systemPreferred: Locale.preferredLanguages)
  }

  var locale: Locale { resolvedLanguage.locale }

  func select(_ language: AppLanguage?) {
    guard language != selection else { return }
    selection = language
    if let language {
      defaults.set(language.rawValue, forKey: Self.storageKey)
    } else {
      defaults.removeObject(forKey: Self.storageKey)
    }
    reloadToken = UUID()
  }
}

/// Localizes app strings in the persisted language and loads the matching `.lproj` bundle.
///
/// SwiftUI's `.environment(\.locale, …)` covers `Text("…")` and other `LocalizedStringKey` APIs. This
/// helper covers everything SwiftUI cannot localize from the environment: `String`-typed labels,
/// state/error messages, formatted values and the CarPlay coordinator. CarPlay runs in its own scene
/// without a SwiftUI environment, so it reads ``LanguageStore`` and uses the explicit language
/// bundle here; no `CPTemplate` string is hardcoded.
@MainActor
enum AppLocalization {
  static var language: AppLanguage { LanguageStore.shared.resolvedLanguage }

  static var locale: Locale { language.locale }

  /// The compiled `.lproj` bundle for `language`, or `.main` when the catalog has not been built yet
  /// (for instance in a SwiftUI preview).
  static func bundle(for language: AppLanguage) -> Bundle {
    guard
      let path = Bundle.main.path(forResource: language.bundleName, ofType: "lproj"),
      let bundle = Bundle(path: path)
    else {
      return .main
    }
    return bundle
  }

  static var bundle: Bundle { bundle(for: language) }

  /// Localizes `key` with the selected language, using the language-specific `.lproj` bundle.
  static func string(_ key: String.LocalizationValue, comment: StaticString? = nil) -> String {
    String(localized: key, bundle: bundle, locale: locale, comment: comment)
  }

  /// Maps typed client errors to localized messages. Server-provided messages are already meant for
  /// display and are returned unchanged (the backend is the authority for its own wording).
  static func errorText(_ error: Error) -> String {
    if let error = error as? PekwaabClientError {
      switch error {
      case .invalidURL:
        return string("The backend URL is not valid.")
      case .invalidResponse:
        return string("The backend returned an unexpected response.")
      case .transport(let message):
        return string("Could not reach the backend: \(message)")
      case .server(_, let message):
        return message
      case .decoding(let message):
        return string("The backend response could not be read: \(message)")
      case .encoding(let message):
        return string("The request could not be encoded: \(message)")
      }
    }

    if let error = error as? Elm327Error {
      switch error {
      case .notConnected:
        return string("No OBD-II adapter is connected.")
      case .timeout:
        return string("The OBD-II adapter did not answer in time.")
      case .noData:
        return string("The vehicle returned NO DATA for that request.")
      case .unsupportedCommand(let command):
        return string("The adapter does not support \(command).")
      case .malformed(let message):
        return string("Unexpected OBD-II response: \(message)")
      case .transport(let message):
        return string("OBD-II link error: \(message)")
      case .bluetoothUnavailable(let message):
        // CoreBluetooth supplies the reason; the app localizes the prefix.
        return string("Bluetooth is unavailable: \(message)")
      case .noAdapterFound:
        return string("No ELM327, OBD or V-Link Bluetooth LE adapter was found.")
      }
    }

    return error.localizedDescription
  }
}
