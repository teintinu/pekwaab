import Foundation

/// State machine behind the M1 map screen; owns every rule and timer.
public final class MapScreenModel {
    public static let soundMenuMs: Int64 = 1_500
    public static let lookAheadMeters = 130.0

    private let clock: Clock
    private let vehicle = SimulatedVehicle()
    private var position = (lng: Route.points[0].lng, lat: Route.points[0].lat)
    private var heading = 0.0
    private var lastTickMs: Int64
    private var paused = false
    private var follow = true
    private var night = false
    private var mode: DriveMode = .drive
    private var sound = "all"
    private let soundMenu = AutoDismiss(durationMs: MapScreenModel.soundMenuMs)

    public init(clock: Clock) {
        self.clock = clock
        lastTickMs = clock.nowMs()
    }

    public func update() -> MapScreenView {
        let now = clock.nowMs()
        let dt = min(max(Double(now - lastTickMs) / 1_000, 0), 0.5)
        lastTickMs = now
        if !paused && dt > 0 {
            let next = vehicle.tick(seconds: dt)
            position = (next.lng, next.lat)
            heading = next.headingDeg
        }
        return view(now)
    }

    public func dispatch(_ intent: MapIntent) {
        switch intent {
        case .togglePause: paused.toggle()
        case .toggleFollow: follow.toggle()
        case .recenter: follow = true
        case .toggleNight: night.toggle()
        case .setMode(let next): mode = next; vehicle.setMode(next)
        case .toggleSound: soundMenu.toggle(nowMs: clock.nowMs())
        case .selectSound(let option): sound = option; soundMenu.close()
        }
    }

    private func view(_ now: Int64) -> MapScreenView {
        let total = Route.lengthMeters()
        let remaining = max(total - (vehicle.travelledMeters.truncatingRemainder(dividingBy: total)), 0)
        let speed = mode.speedKmh
        let minutes = max(1, Int((remaining / 1_000 / speed * 60).rounded()))
        let arrival = Date(timeIntervalSince1970: Double(now) / 1_000 + Double(minutes) * 60)
        let parts = Calendar.current.dateComponents([.hour, .minute], from: arrival)
        let arrivalText = String(format: "%02d:%02d", parts.hour ?? 0, parts.minute ?? 0)
        let cost = Route.tripCost(distanceKm: remaining / 1_000)
        let soundVisible = soundMenu.isOpen(now)

        return MapScreenView(
            map: MapCamera(
                bearingDeg: heading,
                pitchDeg: 50,
                lookAheadMeters: Self.lookAheadMeters,
                style: night ? .night : .day
            ),
            vehicle: VehicleView(
                anchor: "bottom-center",
                lng: position.lng,
                lat: position.lat,
                headingDeg: heading,
                shape: "disc"
            ),
            instruction: InstructionView(
                turn: "straight",
                distance: "100 m",
                street: Route.streets[0]
            ),
            speed: SpeedView(value: String(Int(speed)), unit: "km/h"),
            stats: [
                StatView(id: "arrival", value: arrivalText, label: "arrival"),
                StatView(id: "remaining", value: String(format: "%.1f", remaining / 1_000), label: "km"),
                StatView(id: "minutes", value: String(minutes), label: "min"),
                StatView(id: "cost", value: String(format: "€ %.2f", cost), label: "fuel"),
            ],
            actions: [
                ActionView(id: "mode", label: "Mode", pressed: nil, value: mode.rawValue, options: DriveMode.allCases.map(\.rawValue)),
                ActionView(id: "pause", label: paused ? "Resume" : "Pause", pressed: paused, value: nil, options: nil),
                ActionView(id: "follow", label: "Follow", pressed: follow, value: nil, options: nil),
                ActionView(id: "night", label: "Night", pressed: night, value: nil, options: nil),
                ActionView(id: "sound", label: "Sound", pressed: soundVisible, value: nil, options: nil),
            ],
            sound: SoundView(visible: soundVisible, progress: soundMenu.progress(now), options: ["mute", "alerts", "all"], selected: sound),
            flags: MapFlags(paused: paused, follow: follow, night: night, mode: mode)
        )
    }
}
