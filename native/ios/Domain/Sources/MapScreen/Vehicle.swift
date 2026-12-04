import Foundation

public struct VehicleState: Equatable, Sendable {
    public var lng: Double
    public var lat: Double
    public var headingDeg: Double
    public var speedKmh: Double
}

public final class SimulatedVehicle {
    private var segment = 0
    private var progress = 0.0
    private(set) public var travelledMeters = 0.0
    private var speedKmh: Double

    public init(mode: DriveMode = .drive) {
        speedKmh = mode.speedKmh
    }

    public func setMode(_ mode: DriveMode) {
        speedKmh = mode.speedKmh
    }

    public func tick(seconds: Double) -> VehicleState {
        var remaining = speedKmh / 3.6 * seconds
        travelledMeters += remaining
        var guardCount = 0
        while remaining > 0 && guardCount < 64 {
            guardCount += 1
            let a = Route.points[segment]
            let b = Route.points[(segment + 1) % Route.points.count]
            let length = max(Route.distanceMeters(a.lat, a.lng, b.lat, b.lng), 0.5)
            let left = length * (1 - progress)
            if remaining < left {
                progress += remaining / length
                remaining = 0
            } else {
                remaining -= left
                segment = (segment + 1) % Route.points.count
                progress = 0
            }
        }
        let a = Route.points[segment]
        let b = Route.points[(segment + 1) % Route.points.count]
        let lng = a.lng + (b.lng - a.lng) * progress
        let lat = a.lat + (b.lat - a.lat) * progress
        let midLat = (a.lat + b.lat) / 2 * .pi / 180
        let heading = (atan2((b.lng - a.lng) * cos(midLat), b.lat - a.lat) * 180 / .pi + 360)
            .truncatingRemainder(dividingBy: 360)
        return VehicleState(lng: lng, lat: lat, headingDeg: heading, speedKmh: speedKmh)
    }
}
