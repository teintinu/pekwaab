import XCTest
@testable import MapScreen

final class FakeClock: Clock {
    var now: Int64 = 1_000_000
    func nowMs() -> Int64 { now }
    func advance(_ ms: Int64) { now += ms }
}

final class MapScreenModelTests: XCTestCase {
    private func fixture() -> (FakeClock, MapScreenModel) {
        let clock = FakeClock()
        return (clock, MapScreenModel(clock: clock))
    }

    func testStartsDrivingWithFollowOn() {
        let (_, model) = fixture()
        let view = model.update()
        XCTAssertEqual(view.speed.value, "52")
        XCTAssertTrue(view.flags.follow)
        XCTAssertFalse(view.flags.night)
        XCTAssertEqual(view.vehicle.anchor, "bottom-center")
        XCTAssertEqual(view.map.pitchDeg, 50)
    }

    func testMovingUpdatesTheVehicle() {
        let (clock, model) = fixture()
        let start = model.update().vehicle
        clock.advance(1_000)
        let next = model.update().vehicle
        XCTAssertNotEqual(next.lat, start.lat)
    }

    func testPauseFreezesAndResumeContinues() {
        let (clock, model) = fixture()
        _ = model.update()
        model.dispatch(.togglePause)
        let frozen = model.update().vehicle
        clock.advance(1_000)
        XCTAssertEqual(model.update().vehicle.lat, frozen.lat)
        model.dispatch(.togglePause)
        clock.advance(1_000)
        XCTAssertNotEqual(model.update().vehicle.lat, frozen.lat)
    }

    func testFollowNightAndRecenter() {
        let (_, model) = fixture()
        model.dispatch(.toggleFollow)
        model.dispatch(.toggleNight)
        let view = model.update()
        XCTAssertFalse(view.flags.follow)
        XCTAssertTrue(view.flags.night)
        XCTAssertEqual(view.map.style, .night)
        model.dispatch(.recenter)
        XCTAssertTrue(model.update().flags.follow)
    }

    func testWalkModeSpeed() {
        let (_, model) = fixture()
        model.dispatch(.setMode(.walk))
        let view = model.update()
        XCTAssertEqual(view.speed.value, "5")
        XCTAssertEqual(view.flags.mode, .walk)
    }

    func testSoundMenuClosesAfterOneAndAHalfSeconds() {
        let (clock, model) = fixture()
        model.dispatch(.toggleSound)
        XCTAssertTrue(model.update().sound.visible)
        clock.advance(MapScreenModel.soundMenuMs - 1)
        XCTAssertTrue(model.update().sound.visible)
        clock.advance(1)
        XCTAssertFalse(model.update().sound.visible)
    }

    func testSoundProgressGrowsAndTogglingCloses() {
        let (clock, model) = fixture()
        model.dispatch(.toggleSound)
        XCTAssertEqual(model.update().sound.progress, 0, accuracy: 0.01)
        clock.advance(MapScreenModel.soundMenuMs / 2)
        XCTAssertEqual(model.update().sound.progress, 0.5, accuracy: 0.05)
        model.dispatch(.toggleSound)
        let view = model.update()
        XCTAssertFalse(view.sound.visible)
        XCTAssertEqual(view.sound.progress, 0, accuracy: 0.01)
    }

    func testSelectingSoundClosesTheMenu() {
        let (_, model) = fixture()
        model.dispatch(.toggleSound)
        model.dispatch(.selectSound("mute"))
        let view = model.update()
        XCTAssertFalse(view.sound.visible)
        XCTAssertEqual(view.sound.selected, "mute")
    }

    func testStorePublishesTheSharedView() {
        let store = MapScreenStore(clock: FakeClock())
        var observed: MapScreenView?
        store.observe { observed = $0 }
        store.dispatch(.toggleNight)
        XCTAssertEqual(observed?.flags.night, true)
        XCTAssertEqual(store.view.flags.night, true)
    }

    func testStatsExposeArrivalDistanceTimeAndCost() {
        let (_, model) = fixture()
        XCTAssertEqual(model.update().stats.map(\.id), ["arrival", "remaining", "minutes", "cost"])
    }
}
