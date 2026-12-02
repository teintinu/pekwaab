import Combine
import Foundation
import PekwaabClient

/// Persisted backend configuration.
@MainActor
final class BackendSettings: ObservableObject {
  static let defaultBaseURLString = "http://127.0.0.1:8080"
  private static let storageKey = "pekwaab.backendBaseURL"

  @Published var baseURLString: String {
    didSet {
      guard baseURLString != oldValue else { return }
      defaults.set(baseURLString, forKey: Self.storageKey)
    }
  }

  private let defaults: UserDefaults

  init(defaults: UserDefaults = .standard) {
    self.defaults = defaults
    self.baseURLString =
      defaults.string(forKey: Self.storageKey) ?? Self.defaultBaseURLString
  }

  var baseURL: URL? {
    PekwaabClient.normalizedBaseURL(from: baseURLString)
  }

  var client: PekwaabClient? {
    guard let baseURL else { return nil }
    return PekwaabClient(baseURL: baseURL)
  }
}
