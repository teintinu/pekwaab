import Foundation

/// Clock port: the model never reads the system time directly.
public protocol Clock {
    func nowMs() -> Int64
}

public struct SystemClock: Clock {
    public init() {}
    public func nowMs() -> Int64 { Int64(Date().timeIntervalSince1970 * 1_000) }
}

public enum MapIntent {
    case togglePause
    case toggleFollow
    case recenter
    case toggleNight
    case setMode(DriveMode)
    case toggleSound
    case selectSound(String)
}

public enum MapStyle: String, Sendable {
    case day
    case night
}

public struct MapCamera: Equatable, Sendable {
    public var bearingDeg: Double
    public var pitchDeg: Double
    public var lookAheadMeters: Double
    public var style: MapStyle
}

public struct VehicleView: Equatable, Sendable {
    public var anchor: String
    public var lng: Double
    public var lat: Double
    public var headingDeg: Double
    public var shape: String
}

public struct InstructionView: Equatable, Sendable {
    public var turn: String
    public var distance: String
    public var street: String
}

public struct SpeedView: Equatable, Sendable {
    public var value: String
    public var unit: String
}

public struct StatView: Equatable, Identifiable, Sendable {
    public var id: String
    public var value: String
    public var label: String
}

public struct ActionView: Equatable, Identifiable, Sendable {
    public var id: String
    public var label: String
    public var pressed: Bool?
    public var value: String?
    public var options: [String]?
}

public struct SoundView: Equatable, Sendable {
    public var visible: Bool
    public var progress: Double
    public var options: [String]
    public var selected: String
}

public struct MapFlags: Equatable, Sendable {
    public var paused: Bool
    public var follow: Bool
    public var night: Bool
    public var mode: DriveMode
}

/// Everything a renderer needs: what to draw and where to anchor it.
public struct MapScreenView: Equatable, Sendable {
    public var map: MapCamera
    public var vehicle: VehicleView
    public var instruction: InstructionView
    public var speed: SpeedView
    public var stats: [StatView]
    public var actions: [ActionView]
    public var sound: SoundView
    public var flags: MapFlags
}
