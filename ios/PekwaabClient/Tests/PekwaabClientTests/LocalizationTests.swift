import Foundation
import XCTest
@testable import PekwaabClient

final class AppLanguageTests: XCTestCase {
  // MARK: - Resolution order: stored -> system -> base

  func testStoredLanguageWinsOverTheSystemLanguage() {
    XCTAssertEqual(
      AppLanguage.resolve(storedCode: "ru", systemPreferred: ["pt-BR", "en-US"]),
      .russian
    )
    XCTAssertEqual(
      AppLanguage.resolve(stored: .german, systemPreferred: ["fr-FR"]),
      .german
    )
  }

  func testSystemPreferredLanguageIsUsedWithoutAStoredChoice() {
    XCTAssertEqual(
      AppLanguage.resolve(stored: nil, systemPreferred: ["pt-BR", "en-US"]),
      .portuguese
    )
    XCTAssertEqual(
      AppLanguage.resolve(stored: .none, systemPreferred: ["zh-Hans-CN", "en-US"]),
      .chinese
    )
  }

  func testBaseLanguageIsUsedWhenNothingMatches() {
    XCTAssertEqual(AppLanguage.resolve(stored: nil, systemPreferred: []), .english)
    XCTAssertEqual(
      AppLanguage.resolve(stored: nil, systemPreferred: ["ja-JP", "ko-KR"]),
      .english
    )
    XCTAssertEqual(
      AppLanguage.resolve(storedCode: "xx", systemPreferred: ["ja-JP"]),
      .english
    )
  }

  func testUnsupportedStoredCodeFallsThroughToTheSystemLanguage() {
    XCTAssertEqual(
      AppLanguage.resolve(storedCode: "ja", systemPreferred: ["es-ES"]),
      .spanish
    )
  }

  func testRegionalAndUnderscoreIdentifiersMatchTheBaseLanguage() {
    XCTAssertEqual(
      AppLanguage.resolve(stored: nil, systemPreferred: ["pt_PT"]),
      .portuguese
    )
    XCTAssertEqual(
      AppLanguage.resolve(storedCode: "en-GB", systemPreferred: []),
      .english
    )
    XCTAssertEqual(
      AppLanguage.resolve(storedCode: "zh-Hant-TW", systemPreferred: []),
      .chinese
    )
  }

  // MARK: - Picker metadata

  func testEveryLanguageHasAUniqueEndonymAndBundleName() {
    let names = AppLanguage.allCases.map(\.displayName)
    XCTAssertEqual(names.count, 8)
    XCTAssertEqual(Set(names).count, names.count)
    XCTAssertEqual(AppLanguage.allCases.map(\.bundleName), AppLanguage.allCases.map(\.rawValue))
    XCTAssertFalse(names.contains(where: { $0.isEmpty }))
  }

  func testLocaleIdentifiersPreserveTheLanguageCode() {
    for language in AppLanguage.allCases {
      let locale = language.locale
      let code = locale.language.languageCode?.identifier.lowercased() ?? ""
      let expected = language == .chinese ? "zh" : language.rawValue
      XCTAssertEqual(code, expected, "unexpected locale for \(language.rawValue)")
    }
  }

  func testChineseMatchesAnyChineseVariantButNotOtherLanguages() {
    XCTAssertTrue(AppLanguage.chinese.matches(languageIdentifier: "zh-Hans"))
    XCTAssertTrue(AppLanguage.chinese.matches(languageIdentifier: "zh-Hant-HK"))
    XCTAssertFalse(AppLanguage.chinese.matches(languageIdentifier: "ja-JP"))
    XCTAssertFalse(AppLanguage.french.matches(languageIdentifier: "de-DE"))
  }
}
