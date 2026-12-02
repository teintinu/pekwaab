import Foundation

/// A language the app ships UI translations for.
///
/// The package is platform-light, so the enum intentionally contains only language identity and
/// resolution rules. The SwiftUI app maps ``AppLanguage`` to a `Locale`, an `.lproj` bundle and a
/// persisted `UserDefaults` value.
public enum AppLanguage: String, CaseIterable, Identifiable, Sendable, Codable {
  case english = "en"
  case portuguese = "pt"
  case spanish = "es"
  case french = "fr"
  case german = "de"
  case dutch = "nl"
  case russian = "ru"
  case chinese = "zh-Hans"

  /// The source language of the string catalog; used when nothing else matches.
  public static let base: AppLanguage = .english

  public var id: String { rawValue }

  /// Endonym shown in the in-app language picker.
  public var displayName: String {
    switch self {
    case .english: return "English"
    case .portuguese: return "Português"
    case .spanish: return "Español"
    case .french: return "Français"
    case .german: return "Deutsch"
    case .dutch: return "Nederlands"
    case .russian: return "Русский"
    case .chinese: return "中文"
    }
  }

  /// Locale identifier used for `String(localized:)`, `Text` and date/number formatting.
  public var locale: Locale {
    Locale(identifier: rawValue)
  }

  /// Name of the compiled localization directory (`.lproj`) in the app bundle.
  public var bundleName: String { rawValue }

  /// Whether a BCP-47 language identifier belongs to this language.
  ///
  /// Region and script subtags are ignored (`pt-BR`, `pt_PT`, `zh-Hans-CN`, `en-US`), which keeps the
  /// picker useful when iOS reports a regional variant.
  public func matches(languageIdentifier identifier: String) -> Bool {
    let normalized = identifier
      .replacingOccurrences(of: "_", with: "-")
      .lowercased()
    guard !normalized.isEmpty else { return false }
    if self == .chinese {
      // `zh-Hans` is shipped; accept any Chinese variant and fall back to it.
      return normalized == "zh" || normalized.hasPrefix("zh-")
    }
    let code = rawValue.lowercased()
    return normalized == code || normalized.hasPrefix(code + "-")
  }

  /// Resolves the language to display, in priority order:
  /// 1. the persisted user choice (`stored`), when it is a supported language or variant;
  /// 2. the first supported system preferred language;
  /// 3. ``base`` (English), so the app never renders an empty localization.
  public static func resolve(storedCode: String?, systemPreferred: [String]) -> AppLanguage {
    if let storedCode, let language = match(identifier: storedCode) {
      return language
    }
    for identifier in systemPreferred {
      if let language = match(identifier: identifier) {
        return language
      }
    }
    return base
  }

  /// Typed overload for callers that already have an ``AppLanguage``.
  public static func resolve(
    stored: AppLanguage?,
    systemPreferred: [String]
  ) -> AppLanguage {
    if let stored { return stored }
    return systemPreferred.lazy.compactMap { match(identifier: $0) }.first ?? base
  }

  private static func match(identifier: String) -> AppLanguage? {
    if let exact = AppLanguage(rawValue: identifier) {
      return exact
    }
    return allCases.first { $0.matches(languageIdentifier: identifier) }
  }
}
