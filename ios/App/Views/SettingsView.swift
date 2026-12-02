import PekwaabClient
import SwiftUI

struct SettingsView: View {
  @EnvironmentObject private var state: AppState
  @EnvironmentObject private var planner: RoutePlanner
  @EnvironmentObject private var language: LanguageStore

  @State private var urlText = ""
  @State private var validationMessage: String?
  @State private var check: AppState.ConnectionCheck?
  @State private var isChecking = false

  var body: some View {
    NavigationStack {
      Form {
        languageSection

        Section {
          TextField("http://127.0.0.1:8080", text: $urlText)
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .keyboardType(.URL)

          Button("Save backend URL") {
            save()
          }

          Button {
            testConnection()
          } label: {
            HStack {
              if isChecking {
                ProgressView()
                  .controlSize(.small)
              }
              Text("Test connection")
            }
          }
          .disabled(isChecking)

          if let validationMessage {
            Text(validationMessage)
              .font(.footnote)
              .foregroundStyle(.red)
          }
          if let check {
            Text(check.message)
              .font(.footnote)
              .foregroundStyle(check.succeeded ? .green : .red)
          }
        } header: {
          Text("Backend")
        } footer: {
          Text(
            "Default: \(BackendSettings.defaultBaseURLString). In the Simulator 127.0.0.1 is your Mac. On a physical iPhone use the Mac's LAN IP and start the backend on port 8080. Plain HTTP is allowed in this v0.0.1 build; use HTTPS for a real deployment."
          )
        }

        Section("Connectivity") {
          LabeledContent(
            "Network",
            value: state.isOnline
              ? AppLocalization.string("Online")
              : AppLocalization.string("Offline")
          )
          LabeledContent("Queued hazard reports", value: "\(state.pendingReportCount)")
          if state.exhaustedReportCount > 0 {
            LabeledContent("Retry limit reached", value: "\(state.exhaustedReportCount)")
              .foregroundStyle(.orange)
          }
          if let syncError = state.syncError {
            Text(syncError)
              .font(.caption)
              .foregroundStyle(.secondary)
          }

          Button("Send queued reports now") {
            Task { await state.flushPendingReports() }
          }
          .disabled(!state.isOnline || state.pendingReportCount == 0)

          if state.exhaustedReportCount > 0 {
            Button("Retry reports at the limit") {
              Task { await state.retryExhaustedReports() }
            }
            .disabled(!state.isOnline)

            Button("Discard reports at the limit", role: .destructive) {
              Task { await state.discardExhaustedReports() }
            }
          }
        }

        Section {
          LabeledContent("Vehicle", value: cacheValue(
            present: state.vehicle != nil,
            date: state.vehicleCachedAt,
            cached: state.vehicleIsCached
          ))
          LabeledContent("Hazards", value: cacheValue(
            present: !state.hazards.isEmpty,
            date: state.hazardsUpdatedAt,
            cached: state.hazardsIsCached
          ))
          LabeledContent("Energy estimate", value: cacheValue(
            present: state.estimate != nil,
            date: state.estimateUpdatedAt,
            cached: state.estimateIsCached
          ))
          LabeledContent("Route plan", value: cacheValue(
            present: planner.route != nil,
            date: planner.savedAt,
            cached: planner.isCached
          ))

          Button("Clear cached route", role: .destructive) {
            Task { await planner.clear() }
          }
          .disabled(planner.isPlanning || (planner.route == nil && planner.savedAt == nil))
        } header: {
          Text("Offline cache")
        } footer: {
          Text(
            "Cached JSON lives in Application Support. Offline screens always say when data is cached; the app never computes energy locally — it reuses the last API estimate."
          )
        }

        Section("About") {
          LabeledContent("Version", value: "0.0.1")
          LabeledContent("CarPlay", value: "com.apple.developer.carplay-maps")
          Text(
            "CarPlay requires Apple approval of the CarPlay Maps entitlement and a real head unit. It is not available in the Simulator."
          )
          .font(.caption)
          .foregroundStyle(.secondary)
        }
      }
      .navigationTitle("Settings")
      .onAppear {
        urlText = state.settings.baseURLString
      }
    }
  }

  private var languageSection: some View {
    Section {
      Picker("Language", selection: languageSelection) {
        Text("System default").tag(AppLanguage?.none)
        ForEach(AppLanguage.allCases) { language in
          Text(verbatim: language.displayName).tag(Optional(language))
        }
      }
    } header: {
      Text("Language")
    } footer: {
      Text("Changes apply immediately. CarPlay uses the same language.")
    }
  }

  private var languageSelection: Binding<AppLanguage?> {
    Binding(
      get: { language.selection },
      set: { language.select($0) }
    )
  }

  private func cacheValue(present: Bool, date: Date?, cached: Bool) -> String {
    guard present else { return AppLocalization.string("None yet") }
    guard let date else {
      return cached
        ? AppLocalization.string("Cached")
        : AppLocalization.string("Live")
    }
    return cached
      ? AppLocalization.string("Cached \(PekwaabFormat.time(date))")
      : AppLocalization.string("Updated \(PekwaabFormat.time(date))")
  }

  private func save() {
    if state.applyBaseURL(urlText) {
      urlText = state.settings.baseURLString
      validationMessage = nil
      check = nil
    } else {
      validationMessage = AppLocalization.string(
        "Enter a full http:// or https:// URL, for example http://127.0.0.1:8080."
      )
    }
  }

  private func testConnection() {
    isChecking = true
    check = nil
    Task { @MainActor in
      check = await state.checkConnection(urlText)
      isChecking = false
    }
  }
}
