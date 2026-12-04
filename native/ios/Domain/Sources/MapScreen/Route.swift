import Foundation

public enum DriveMode: String, CaseIterable, Sendable {
    case drive
    case walk

    public var speedKmh: Double {
        switch self {
        case .drive: 52
        case .walk: 5
        }
    }
}

public enum Route {
    public static let points: [(lng: Double, lat: Double)] = [
        (13.405, 52.52),
        (13.409, 52.5215),
        (13.4135, 52.523),
        (13.418, 52.5245),
        (13.4225, 52.526),
        (13.4185, 52.5275),
        (13.414, 52.5265),
        (13.4095, 52.525),
        (13.405, 52.52),
    ]
    public static let streets = [
        "Alte Jakobstraße",
        "Rungestraße",
        "Axel-Springer-Straße",
        "Grunerstraße",
        "Alexanderstraße",
        "Rathausstraße",
        "Spandauer Straße",
        "Gertraudenstraße",
        "Alte Jakobstraße",
    ]
    public static let fuelConsumptionLPer100Km = 7.5
    public static let fuelPricePerL = 1.75
    public static let earthRadiusM = 6_371_000.0

    public static func tripCost(distanceKm: Double) -> Double {
        distanceKm * fuelConsumptionLPer100Km * fuelPricePerL / 100
    }

    public static func distanceMeters(
        _ aLat: Double, _ aLng: Double, _ bLat: Double, _ bLng: Double
    ) -> Double {
        let dLat = (bLat - aLat) * .pi / 180
        let dLng = (bLng - aLng) * .pi / 180
        let lat = (aLat + bLat) / 2 * .pi / 180
        return ((dLat * earthRadiusM) * (dLat * earthRadiusM)
            + (dLng * earthRadiusM * cos(lat)) * (dLng * earthRadiusM * cos(lat))).squareRoot()
    }

    public static func lengthMeters() -> Double {
        var total = 0.0
        for index in 0..<(points.count - 1) {
            total += distanceMeters(
                points[index].lat, points[index].lng,
                points[index + 1].lat, points[index + 1].lng
            )
        }
        return total
    }

    public static func offset(
        lng: Double, lat: Double, bearingDeg: Double, meters: Double
    ) -> (lng: Double, lat: Double) {
        let angular = meters / earthRadiusM
        let bearing = bearingDeg * .pi / 180
        let lat1 = lat * .pi / 180
        let lng1 = lng * .pi / 180
        let lat2 = asin(sin(lat1) * cos(angular) + cos(lat1) * sin(angular) * cos(bearing))
        let lng2 = lng1 + atan2(
            sin(bearing) * sin(angular) * cos(lat1),
            cos(angular) - sin(lat1) * sin(lat2)
        )
        return (lng2 * 180 / .pi, lat2 * 180 / .pi)
    }
}
