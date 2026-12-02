import PekwaabClient
import SwiftUI

/// Display-only presentation for API enums. Business rules stay in the domain/API.
extension HazardKind {
  var title: String {
    switch self {
    case .accident: return "Accident"
    case .hazard: return "Hazard"
    case .pothole: return "Pothole"
    case .roadClosure: return "Road closure"
    case .construction: return "Construction"
    case .stoppedVehicle: return "Stopped vehicle"
    case .flooding: return "Flooding"
    case .debris: return "Debris"
    case .animal: return "Animal"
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

extension VehicleKind {
  var title: String {
    switch self {
    case .electric: return "Electric"
    case .combustion: return "Combustion"
    case .hybrid: return "Hybrid"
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

enum PekwaabFormat {
  static func distance(_ meters: Double) -> String {
    if meters < 1_000 {
      return String(format: "%.0f m", meters)
    }
    return String(format: "%.1f km", meters / 1_000)
  }

  static func time(_ date: Date?) -> String {
    guard let date else { return "—" }
    return date.formatted(date: .omitted, time: .shortened)
  }

  static func energyMetric(_ estimate: TripEstimate?) -> (title: String, value: String, icon: String) {
    guard let estimate else {
      return ("Energy", "—", "bolt.fill")
    }
    if let wattHours = estimate.energyWh {
      let value = wattHours >= 1_000
        ? String(format: "%.2f kWh", wattHours / 1_000)
        : String(format: "%.0f Wh", wattHours)
      return ("Energy", value, "bolt.fill")
    }
    if let liters = estimate.fuelLiters {
      return ("Fuel", String(format: "%.2f L", liters), "fuelpump.fill")
    }
    return ("Energy", "—", "bolt.fill")
  }
}
