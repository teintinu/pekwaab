import PekwaabClient
import SwiftUI

struct VehicleView: View {
  @EnvironmentObject private var state: AppState

  @State private var kind: VehicleKind = .electric
  @State private var batteryKwh = "60"
  @State private var referenceConsumption = "160"
  @State private var fuelConsumption = ""
  @State private var tankLiters = ""
  @State private var massKg = "1900"
  @State private var dragArea = "0.62"
  @State private var socPercent = "80"

  @State private var message: String?
  @State private var isError = false
  @State private var isSaving = false
  @State private var didLoad = false

  var body: some View {
    NavigationStack {
      Form {
        if state.vehicleIsCached {
          Section {
            Label(
              "Showing the cached profile from \(PekwaabFormat.time(state.vehicleCachedAt))",
              systemImage: "clock.arrow.circlepath"
            )
            .foregroundStyle(.orange)
          }
        }

        Section {
          Picker("Powertrain", selection: $kind) {
            ForEach(VehicleKind.allCases, id: \.self) { kind in
              Text(kind.title).tag(kind)
            }
          }
          .pickerStyle(.segmented)
        } footer: {
          Text("The backend validates the profile for the selected powertrain.")
        }

        Section("Battery (electric / hybrid)") {
          numberField("Usable capacity (kWh)", text: $batteryKwh)
          numberField("Reference consumption (Wh/km)", text: $referenceConsumption)
          numberField("State of charge (%)", text: $socPercent)
        }

        Section("Fuel (combustion / hybrid)") {
          numberField("Consumption (L/100 km)", text: $fuelConsumption)
          numberField("Tank capacity (L)", text: $tankLiters)
        }

        Section("Physics") {
          numberField("Kerb mass (kg)", text: $massKg)
          numberField("Drag area Cd·A (m²)", text: $dragArea)
        }

        Section {
          Button {
            save()
          } label: {
            HStack {
              if isSaving {
                ProgressView()
                  .controlSize(.small)
              }
              Text("Save profile")
            }
          }
          .disabled(isSaving || !state.isOnline)

          if !state.isOnline {
            Text("Saving needs a connection. The cached profile is still shown offline.")
              .font(.caption)
              .foregroundStyle(.secondary)
          } else if let message {
            Text(message)
              .font(.footnote)
              .foregroundStyle(isError ? .red : .secondary)
          } else if let error = state.vehicleError {
            Text(error)
              .font(.footnote)
              .foregroundStyle(.red)
          }
        } footer: {
          Text(
            "GET and PUT /v1/vehicle. The cached copy is kept in Application Support."
          )
        }
      }
      .navigationTitle("Vehicle")
      .refreshable {
        await reload()
      }
      .task {
        await loadIfNeeded()
      }
    }
  }

  private func numberField(_ title: LocalizedStringKey, text: Binding<String>) -> some View {
    TextField(title, text: text)
      .keyboardType(.decimalPad)
      .textInputAutocapitalization(.never)
      .autocorrectionDisabled()
  }

  @MainActor
  private func loadIfNeeded() async {
    guard !didLoad else { return }
    didLoad = true
    await reload()
  }

  @MainActor
  private func reload() async {
    await state.loadVehicle()
    if let profile = state.vehicle {
      populate(profile)
      message = nil
      isError = false
    } else if let error = state.vehicleError {
      message = error
      isError = true
    }
  }

  private func populate(_ profile: VehicleProfile) {
    kind = profile.kind
    batteryKwh = format(profile.batteryKwhUsable)
    referenceConsumption = format(profile.referenceConsumptionWhPerKm)
    fuelConsumption = format(profile.fuelLPer100km)
    tankLiters = format(profile.tankLiters)
    massKg = format(profile.massKg)
    dragArea = format(profile.dragArea)
    socPercent = format(profile.socPercent)
  }

  private func format(_ value: Double?) -> String {
    guard let value else { return "" }
    return String(format: "%g", locale: AppLocalization.locale, value)
  }

  private func parse(_ text: String) -> Double? {
    let normalized = text
      .trimmingCharacters(in: .whitespacesAndNewlines)
      .replacingOccurrences(of: ",", with: ".")
    guard !normalized.isEmpty else { return nil }
    return Double(normalized)
  }

  private func buildProfile() -> VehicleProfile? {
    let fields = [
      batteryKwh, referenceConsumption, fuelConsumption, tankLiters, massKg, dragArea, socPercent,
    ]
    for field in fields where !field.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
      if parse(field) == nil {
        message = AppLocalization.string("Enter numbers using digits, a dot or a comma.")
        isError = true
        return nil
      }
    }

    return VehicleProfile(
      kind: kind,
      batteryKwhUsable: parse(batteryKwh),
      referenceConsumptionWhPerKm: parse(referenceConsumption),
      fuelLPer100km: parse(fuelConsumption),
      tankLiters: parse(tankLiters),
      massKg: parse(massKg),
      dragArea: parse(dragArea),
      socPercent: parse(socPercent)
    )
  }

  private func save() {
    guard let profile = buildProfile() else { return }
    isSaving = true
    message = nil
    Task { @MainActor in
      do {
        try await state.saveVehicle(profile)
        if let saved = state.vehicle {
          populate(saved)
        }
        message = AppLocalization.string("Profile saved.")
        isError = false
      } catch {
        message = AppLocalization.errorText(error)
        isError = true
      }
      isSaving = false
    }
  }
}
