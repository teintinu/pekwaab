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

extension PlaceKind {
  var title: String {
    switch self {
    case .fuel: return "Fuel"
    case .charging: return "Charging"
    case .food: return "Food"
    case .parking: return "Parking"
    case .lodging: return "Lodging"
    case .shop: return "Shop"
    case .attraction: return "Attraction"
    case .other: return "Place"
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
  var title: String {
    switch self {
    case .jam: return "Traffic jam"
    case .accident: return "Accident"
    case .construction: return "Construction"
    case .roadClosure: return "Road closure"
    case .hazard: return "Hazard"
    case .weather: return "Weather"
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

  /// Human duration for a route or a charging stop.
  static func duration(_ seconds: Double) -> String {
    guard seconds.isFinite, seconds > 0 else { return "—" }
    if seconds < 60 {
      return "< 1 min"
    }
    let totalMinutes = Int((seconds / 60).rounded())
    let hours = totalMinutes / 60
    let minutes = totalMinutes % 60
    if hours == 0 {
      return "\(minutes) min"
    }
    return minutes == 0 ? "\(hours) h" : "\(hours) h \(minutes) min"
  }

  static func percent(_ value: Double?) -> String {
    guard let value else { return "—" }
    return "\(Int(value.rounded()))%"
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
