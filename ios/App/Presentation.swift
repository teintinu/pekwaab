import PekwaabClient
import SwiftUI

/// Display-only presentation for API enums. Business rules stay in the domain/API.
extension HazardKind {
  @MainActor
  var title: String {
    switch self {
    case .accident: return AppLocalization.string("Accident")
    case .hazard: return AppLocalization.string("Hazard")
    case .pothole: return AppLocalization.string("Pothole")
    case .roadClosure: return AppLocalization.string("Road closure")
    case .construction: return AppLocalization.string("Construction")
    case .stoppedVehicle: return AppLocalization.string("Stopped vehicle")
    case .flooding: return AppLocalization.string("Flooding")
    case .debris: return AppLocalization.string("Debris")
    case .animal: return AppLocalization.string("Animal")
    }
  }

  var symbolName: String {
    switch self {
    case .accident: return "car.2.fill"
    case .hazard: return "exclamationmark.triangle.fill"
    case .pothole: return "circle.dashed"
    case .roadClosure: return "nosign"
    case .construction: return "hammer.fill"
    case .stoppedVehicle: return "car.fill"
    case .flooding: return "drop.fill"
    case .debris: return "shippingbox.fill"
    case .animal: return "pawprint.fill"
    }
  }

  var tint: Color {
    switch self {
    case .accident, .roadClosure: return .red
    case .hazard, .construction, .pothole: return .orange
    case .stoppedVehicle, .flooding: return .blue
    case .debris: return .brown
    case .animal: return .green
    }
  }

  /// Pothole first: it is the one-tap report in the car.
  static var reportOrder: [HazardKind] {
    [
      .pothole, .accident, .hazard, .debris, .flooding, .roadClosure,
      .construction, .stoppedVehicle, .animal,
    ]
  }
}

/// Display-only presentation for proximity alert kinds. Unknown wire values reuse the generic
/// hazard label instead of showing a raw enum value.
extension HazardAlertKind {
  @MainActor
  var title: String {
    switch self {
    case .accident: return AppLocalization.string("Accident")
    case .hazard, .unknown: return AppLocalization.string("Hazard")
    case .pothole: return AppLocalization.string("Pothole")
    case .roadClosure: return AppLocalization.string("Road closure")
    case .construction: return AppLocalization.string("Construction")
    case .stoppedVehicle: return AppLocalization.string("Stopped vehicle")
    case .flooding: return AppLocalization.string("Flooding")
    case .debris: return AppLocalization.string("Debris")
    case .animal: return AppLocalization.string("Animal")
    }
  }

  var symbolName: String {
    switch self {
    case .accident: return "car.2.fill"
    case .hazard, .unknown: return "exclamationmark.triangle.fill"
    case .pothole: return "circle.dashed"
    case .roadClosure: return "nosign"
    case .construction: return "hammer.fill"
    case .stoppedVehicle: return "car.fill"
    case .flooding: return "drop.fill"
    case .debris: return "shippingbox.fill"
    case .animal: return "pawprint.fill"
    }
  }

  var tint: Color {
    switch self {
    case .accident, .roadClosure: return .red
    case .hazard, .construction, .pothole, .unknown: return .orange
    case .stoppedVehicle, .flooding: return .blue
    case .debris: return .brown
    case .animal: return .green
    }
  }
}

extension VehicleKind {
  @MainActor
  var title: String {
    switch self {
    case .electric: return AppLocalization.string("Electric")
    case .combustion: return AppLocalization.string("Combustion")
    case .hybrid: return AppLocalization.string("Hybrid")
    }
  }

  var symbolName: String {
    switch self {
    case .electric: return "bolt.fill"
    case .combustion: return "fuelpump.fill"
    case .hybrid: return "leaf.fill"
    }
  }
}

extension PlaceKind {
  @MainActor
  var title: String {
    switch self {
    case .fuel: return AppLocalization.string("Fuel")
    case .charging: return AppLocalization.string("Charging")
    case .food: return AppLocalization.string("Food")
    case .parking: return AppLocalization.string("Parking")
    case .lodging: return AppLocalization.string("Lodging")
    case .shop: return AppLocalization.string("Shop")
    case .attraction: return AppLocalization.string("Attraction")
    case .other: return AppLocalization.string("Place")
    }
  }

  var symbolName: String {
    switch self {
    case .fuel: return "fuelpump.fill"
    case .charging: return "bolt.fill"
    case .food: return "fork.knife"
    case .parking: return "parkingsign"
    case .lodging: return "bed.double.fill"
    case .shop: return "bag.fill"
    case .attraction: return "star.fill"
    case .other: return "mappin"
    }
  }

  var tint: Color {
    switch self {
    case .fuel: return .orange
    case .charging: return .green
    case .food: return .pink
    case .parking: return .blue
    case .lodging: return .indigo
    case .shop: return .brown
    case .attraction: return .purple
    case .other: return .secondary
    }
  }
}

extension TrafficKind {
  @MainActor
  var title: String {
    switch self {
    case .jam: return AppLocalization.string("Traffic jam")
    case .accident: return AppLocalization.string("Accident")
    case .construction: return AppLocalization.string("Construction")
    case .roadClosure: return AppLocalization.string("Road closure")
    case .hazard: return AppLocalization.string("Hazard")
    case .weather: return AppLocalization.string("Weather")
    }
  }

  var symbolName: String {
    switch self {
    case .jam: return "car.2.fill"
    case .accident: return "exclamationmark.triangle.fill"
    case .construction: return "hammer.fill"
    case .roadClosure: return "nosign"
    case .hazard: return "exclamationmark.octagon.fill"
    case .weather: return "cloud.rain.fill"
    }
  }

  /// Colour used for the map annotation and the list row.
  var tint: Color {
    switch self {
    case .accident, .roadClosure: return .red
    case .jam, .construction, .hazard: return .orange
    case .weather: return .blue
    }
  }
}

/// Locale-aware display formatting shared by the SwiftUI screens and CarPlay.
@MainActor
enum PekwaabFormat {
  /// The dash shown when a value is unavailable. Punctuation, not prose; kept in the catalog so all
  /// languages can change it if they prefer a different placeholder.
  static var dash: String { AppLocalization.string("—") }

  static func distance(_ meters: Double) -> String {
    if meters < 1_000 {
      return format("%.0f m", meters)
    }
    return format("%.1f km", meters / 1_000)
  }

  static func meters(_ value: Double) -> String {
    format("%.0f m", value)
  }

  static func speed(_ value: Double) -> String {
    format("%.0f km/h", value)
  }

  static func power(_ value: Double) -> String {
    format("%.0f kW", value)
  }

  static func time(_ date: Date?) -> String {
    guard let date else { return dash }
    return date.formatted(
      Date.FormatStyle(date: .omitted, time: .shortened).locale(AppLocalization.locale)
    )
  }

  /// Human duration for a route or a charging stop.
  static func duration(_ seconds: Double) -> String {
    guard seconds.isFinite, seconds > 0 else { return dash }
    if seconds < 60 {
      return AppLocalization.string("< 1 min")
    }
    let totalMinutes = Int((seconds / 60).rounded())
    let hours = totalMinutes / 60
    let minutes = totalMinutes % 60
    if hours == 0 {
      return AppLocalization.string("\(minutes) min")
    }
    return minutes == 0
      ? AppLocalization.string("\(hours) h")
      : AppLocalization.string("\(hours) h \(minutes) min")
  }

  /// Time to a hazard: seconds when it is close, the duration format otherwise. `nil` when the
  /// backend could not derive an ETA (no speed), so the banner simply hides that line.
  static func eta(_ seconds: Double?) -> String? {
    guard let seconds, seconds.isFinite, seconds >= 0 else { return nil }
    if seconds < 60 {
      return format("%.0f s", seconds)
    }
    return duration(seconds)
  }

  static func percent(_ value: Double?) -> String {
    guard let value else { return dash }
    return String(
      format: AppLocalization.string("%lld%%"),
      locale: AppLocalization.locale,
      Int(value.rounded())
    )
  }

  static func energyMetric(
    _ estimate: TripEstimate?
  ) -> (title: String, value: String, icon: String) {
    guard let estimate else {
      return (AppLocalization.string("Energy"), dash, "bolt.fill")
    }
    if let wattHours = estimate.energyWh {
      let value = wattHours >= 1_000
        ? format("%.2f kWh", wattHours / 1_000)
        : format("%.0f Wh", wattHours)
      return (AppLocalization.string("Energy"), value, "bolt.fill")
    }
    if let liters = estimate.fuelLiters {
      return (AppLocalization.string("Fuel"), format("%.2f L", liters), "fuelpump.fill")
    }
    return (AppLocalization.string("Energy"), dash, "bolt.fill")
  }

  private static func format(_ pattern: String.LocalizationValue, _ value: Double) -> String {
    String(format: AppLocalization.string(pattern), locale: AppLocalization.locale, value)
  }
}
