import CoreLocation
import MapKit
import PekwaabClient
import SwiftUI

/// Route tab: a free MapKit map, place search, route planning and the cached offline plan.
struct RouteView: View {
  @EnvironmentObject private var state: AppState
  @EnvironmentObject private var planner: RoutePlanner
  @EnvironmentObject private var guidance: GuidanceSpeaker

  @State private var query = ""
  @State private var camera: MapCameraPosition = .userLocation(fallback: .automatic)
  @FocusState private var searchFocused: Bool

  var body: some View {
    NavigationStack {
      VStack(spacing: 0) {
        mapSection
        ScrollView {
          VStack(spacing: 16) {
            searchCard
            if !planner.searchResults.isEmpty || planner.searchError != nil {
              searchResultsCard
            }
            destinationCard
            if let message = planner.routeError {
              noticeCard(message, systemImage: "exclamationmark.triangle.fill", tint: .orange)
            }
            if let route = planner.route {
              routeSummary(route)
              turnByTurnCard(route)
              estimateCard
              chargingCard
              trafficCard
            } else {
              emptyState
            }
          }
          .padding()
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Color(uiColor: .systemGroupedBackground))
      }
      .navigationTitle("Route")
      .toolbar {
        ToolbarItem(placement: .topBarTrailing) {
          Button(role: .destructive) {
            Task { await planner.clear() }
          } label: {
            Label("Clear route", systemImage: "trash")
          }
          .disabled(planner.isPlanning || (planner.route == nil && planner.savedAt == nil))
        }
      }
      .task {
        await planner.restoreIfNeeded()
        if let route = planner.route {
          fitMap(to: route)
        }
        // Ask for a fix so the map can show the current position even before the first plan.
        _ = await state.currentLocation()
      }
      .task(id: query) {
        await debouncedSearch()
      }
      .onChange(of: planner.route) { oldRoute, newRoute in
        if let newRoute {
          fitMap(to: newRoute)
        }
        // A new plan, a restore or the trash button invalidates the active guidance session.
        if oldRoute != newRoute {
          guidance.stop()
        }
      }
      .onChange(of: state.lastFix?.timestamp) { _, _ in
        guard let fix = state.lastFix else { return }
        guidance.update(location: geoPoint(of: fix))
      }
      .onDisappear {
        // Leaving the Route tab must not keep talking in the background.
        guidance.stop()
      }
    }
  }

  // MARK: - Map

  private var mapSection: some View {
    Map(position: $camera) {
      UserAnnotation()

      if let route = planner.route {
        MapPolyline(coordinates: route.geometry.map { coordinate(of: $0) })
          .stroke(Color.accentColor, lineWidth: 6)
      }

      if let destination = planner.destination {
        Marker(
          destination.name,
          systemImage: destination.kind.symbolName,
          coordinate: coordinate(latitude: destination.lat, longitude: destination.lon)
        )
        .tint(destination.kind.tint)
      }

      ForEach(planner.traffic) { incident in
        Annotation(
          incident.kind.title,
          coordinate: coordinate(latitude: incident.lat, longitude: incident.lon)
        ) {
          TrafficMarker(incident: incident)
        }
      }
    }
    .mapStyle(.standard)
    .frame(height: searchFocused ? 220 : 300)
    .animation(.easeInOut(duration: 0.2), value: searchFocused)
    .overlay(alignment: .topLeading) {
      HStack(spacing: 6) {
        if showsCachedRoute {
          StatusBadge(
            text: AppLocalization.string("Cached \(PekwaabFormat.time(planner.savedAt))"),
            systemImage: "clock.arrow.circlepath",
            tint: .orange
          )
        }
        if !state.isOnline {
          StatusBadge(
            text: AppLocalization.string("Offline"),
            systemImage: "wifi.slash",
            tint: .orange
          )
        }
      }
      .padding(10)
    }
    .overlay(alignment: .bottomTrailing) {
      Button {
        withAnimation(.easeInOut(duration: 0.3)) {
          camera = .userLocation(fallback: .automatic)
        }
      } label: {
        Image(systemName: "location.fill")
          .font(.headline)
          .padding(10)
          .background(.regularMaterial, in: Circle())
      }
      .accessibilityLabel("Center on current location")
      .padding(10)
    }
  }

  // MARK: - Search

  private var searchCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack(spacing: 8) {
        Image(systemName: "magnifyingglass")
          .foregroundStyle(.secondary)
        TextField("Search a destination", text: $query)
          .textInputAutocapitalization(.never)
          .autocorrectionDisabled()
          .focused($searchFocused)
          .submitLabel(.search)
        if planner.isSearching {
          ProgressView()
            .controlSize(.small)
        } else if !query.isEmpty {
          Button {
            query = ""
            planner.clearSearch()
          } label: {
            Image(systemName: "xmark.circle.fill")
              .foregroundStyle(.secondary)
          }
          .accessibilityLabel("Clear search")
        }
      }

      Label(originLabel, systemImage: "location.fill")
        .font(.caption)
        .foregroundStyle(.secondary)

      if !state.isOnline {
        Text("Offline — search needs a connection. The last cached route stays available.")
          .font(.caption)
          .foregroundStyle(.orange)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  private var searchResultsCard: some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack {
        Label("Results", systemImage: "list.bullet")
          .font(.headline)
        Spacer()
        if planner.isSearching {
          ProgressView()
            .controlSize(.small)
        }
      }
      .padding(.bottom, 8)

      if let error = planner.searchError {
        Text(error)
          .font(.footnote)
          .foregroundStyle(.orange)
      }

      ForEach(planner.searchResults) { place in
        Button {
          planner.selectDestination(place)
          searchFocused = false
        } label: {
          HStack(spacing: 12) {
            Image(systemName: place.kind.symbolName)
              .font(.headline)
              .foregroundStyle(.white)
              .frame(width: 32, height: 32)
              .background(place.kind.tint, in: Circle())

            VStack(alignment: .leading, spacing: 2) {
              Text(place.name)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.primary)
              Text(searchResultDetail(place))
                .font(.caption)
                .foregroundStyle(.secondary)
                .lineLimit(1)
            }

            Spacer()

            if planner.destination?.id == place.id {
              Image(systemName: "checkmark.circle.fill")
                .foregroundStyle(.green)
            }
          }
          .padding(.vertical, 6)
        }
        .buttonStyle(.plain)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  // MARK: - Destination and planning

  private var destinationCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack {
        Label("Destination", systemImage: "flag.checkered")
          .font(.headline)
        Spacer()
        if planner.destination != nil {
          Button("Change") {
            planner.clearDestination()
            query = ""
            planner.clearSearch()
            searchFocused = true
          }
          .font(.footnote)
        }
      }

      if let place = planner.destination {
        HStack(spacing: 12) {
          Image(systemName: place.kind.symbolName)
            .font(.headline)
            .foregroundStyle(.white)
            .frame(width: 34, height: 34)
            .background(place.kind.tint, in: Circle())
          VStack(alignment: .leading, spacing: 2) {
            Text(place.name)
              .font(.subheadline.weight(.semibold))
            Text(place.address ?? place.kind.title)
              .font(.caption)
              .foregroundStyle(.secondary)
          }
          Spacer()
        }

        Button {
          Task { await planner.plan(to: place) }
        } label: {
          HStack {
            if planner.isPlanning {
              ProgressView()
                .controlSize(.small)
                .tint(.white)
            }
            Text(
              verbatim: planner.isPlanning
                ? AppLocalization.string("Planning route…")
                : AppLocalization.string("Plan route")
            )
              .font(.headline)
          }
          .frame(maxWidth: .infinity)
          .padding(.vertical, 8)
        }
        .buttonStyle(.borderedProminent)
        .disabled(planner.isPlanning)
      } else {
        Text("Search for a place to plan a route from your current location.")
          .font(.footnote)
          .foregroundStyle(.secondary)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  // MARK: - Route result

  private func routeSummary(_ route: Route) -> some View {
    VStack(alignment: .leading, spacing: 12) {
      HStack {
        Label("Planned route", systemImage: "point.topleft.down.to.point.bottomright.curvepath")
          .font(.headline)
        Spacer()
        freshnessBadge
      }

      if showsCachedRoute {
        Text("Showing the last cached plan from \(PekwaabFormat.time(planner.savedAt)).")
          .font(.caption)
          .foregroundStyle(.orange)
      }

      HStack(spacing: 12) {
        MetricCard(
          icon: "map.fill",
          title: AppLocalization.string("Distance"),
          value: PekwaabFormat.distance(route.distanceM)
        )
        MetricCard(
          icon: "clock.fill",
          title: AppLocalization.string("Duration"),
          value: PekwaabFormat.duration(route.durationS)
        )
        MetricCard(
          icon: "speedometer",
          title: AppLocalization.string("Avg speed"),
          value: PekwaabFormat.speed(route.averageSpeedKmh)
        )
      }

      HStack {
        Label("ETA \(PekwaabFormat.time(planner.etaDate))", systemImage: "flag.checkered")
          .font(.subheadline.weight(.semibold))
        Spacer()
        Text("\(route.geometry.count) points")
          .font(.caption2)
          .foregroundStyle(.secondary)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  /// Turn-by-turn list and the Start/Stop control for spoken guidance.
  private func turnByTurnCard(_ route: Route) -> some View {
    let currentIndex = highlightedStepIndex(for: route)
    return VStack(alignment: .leading, spacing: 12) {
      HStack(spacing: 8) {
        Label("Turn-by-turn", systemImage: "arrow.triangle.turn.up.right.diamond.fill")
          .font(.headline)
        Spacer()
        if !route.steps.isEmpty {
          if guidance.isActive {
            Button {
              guidance.stop()
            } label: {
              Label("Stop guidance", systemImage: "speaker.slash.fill")
            }
            .buttonStyle(.bordered)
            .tint(.red)
            .controlSize(.small)
          } else {
            Button {
              guidance.start(route: route, location: currentGeoPoint)
            } label: {
              Label("Start guidance", systemImage: "speaker.wave.2.fill")
            }
            .buttonStyle(.borderedProminent)
            .controlSize(.small)
          }
        }
      }

      if let message = guidance.statusMessage {
        Label(message, systemImage: "exclamationmark.triangle.fill")
          .font(.footnote)
          .foregroundStyle(.orange)
      }

      if route.steps.isEmpty {
        Text("No turn-by-turn steps are available for this route.")
          .font(.footnote)
          .foregroundStyle(.secondary)
      } else {
        if let currentIndex, route.steps.indices.contains(currentIndex) {
          currentStepBanner(route.steps[currentIndex])
        }

        VStack(spacing: 0) {
          ForEach(route.steps.indices, id: \.self) { index in
            stepRow(
              route.steps[index],
              index: index,
              isCurrent: currentIndex == index,
              isNext: currentIndex.map { $0 + 1 } == index
            )
            if index < route.steps.count - 1 {
              Divider()
                .padding(.leading, 44)
            }
          }
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  /// The instruction being driven right now, shown above the full list while guidance runs.
  private func currentStepBanner(_ step: RouteStep) -> some View {
    HStack(spacing: 12) {
      Image(systemName: step.symbolName)
        .font(.headline)
        .foregroundStyle(.white)
        .frame(width: 38, height: 38)
        .background(Color.accentColor, in: Circle())

      VStack(alignment: .leading, spacing: 3) {
        Text("Now")
          .font(.caption2.weight(.bold))
          .foregroundStyle(Color.accentColor)
        Text(step.localizedInstruction)
          .font(.subheadline.weight(.semibold))
          .fixedSize(horizontal: false, vertical: true)
      }

      Spacer(minLength: 0)
    }
    .padding(12)
    .background(Color.accentColor.opacity(0.12), in: RoundedRectangle(cornerRadius: 14))
    .accessibilityElement(children: .combine)
  }

  private func stepRow(
    _ step: RouteStep,
    index: Int,
    isCurrent: Bool,
    isNext: Bool
  ) -> some View {
    HStack(alignment: .top, spacing: 12) {
      Image(systemName: step.symbolName)
        .font(.subheadline.weight(.semibold))
        .foregroundStyle(isCurrent ? Color.white : Color.accentColor)
        .frame(width: 30, height: 30)
        .background(
          isCurrent ? Color.accentColor : Color.accentColor.opacity(0.12),
          in: Circle()
        )

      VStack(alignment: .leading, spacing: 3) {
        HStack(spacing: 6) {
          Text(step.localizedManeuverTitle)
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(.primary)

          if isCurrent {
            Text("Now")
              .font(.caption2.weight(.bold))
              .foregroundStyle(.white)
              .padding(.horizontal, 7)
              .padding(.vertical, 2)
              .background(Color.accentColor, in: Capsule())
          } else if isNext {
            Text("Next")
              .font(.caption2.weight(.semibold))
              .foregroundStyle(.secondary)
              .padding(.horizontal, 7)
              .padding(.vertical, 2)
              .background(Color.secondary.opacity(0.12), in: Capsule())
          }
        }

        if let detail = step.roadName ?? step.providerDetail {
          Text(detail)
            .font(.caption)
            .foregroundStyle(.secondary)
            .lineLimit(2)
        }
      }

      Spacer(minLength: 8)

      if step.distanceM > 0 {
        Text(PekwaabFormat.distance(step.distanceM))
          .font(.caption.monospacedDigit())
          .foregroundStyle(.secondary)
      }
    }
    .padding(.vertical, 9)
    .padding(.horizontal, 8)
    .background(
      isCurrent ? Color.accentColor.opacity(0.10) : Color.clear,
      in: RoundedRectangle(cornerRadius: 12)
    )
    .accessibilityElement(children: .combine)
    .accessibilityLabel(step.localizedInstruction)
  }

  /// The step highlighted in the list. While guidance runs this is the speaker's current step;
  /// before Start it is still derived from the last fix, so the list shows where the driver is.
  private func highlightedStepIndex(for route: Route) -> Int? {
    if guidance.isActive {
      return guidance.currentStepIndex
    }
    guard let location = currentGeoPoint else { return nil }
    return RouteGuidance(route: route).progress(at: location).currentStepIndex
  }

  @ViewBuilder
  private var estimateCard: some View {
    VStack(alignment: .leading, spacing: 12) {
      HStack {
        Label("Energy", systemImage: "bolt.fill")
          .font(.headline)
        Spacer()
        if showsCachedRoute {
          StatusBadge(
            text: AppLocalization.string("Cached"),
            systemImage: "clock.arrow.circlepath",
            tint: .orange
          )
        }
      }

      if let estimate = planner.estimate {
        let energy = PekwaabFormat.energyMetric(estimate)
        HStack(spacing: 12) {
          MetricCard(icon: energy.icon, title: energy.title, value: energy.value)
          MetricCard(
            icon: "battery.75",
            title: AppLocalization.string("SoC after"),
            value: PekwaabFormat.percent(estimate.socAfterPercent)
          )
          MetricCard(
            icon: "arrow.up.forward",
            title: AppLocalization.string("Climb"),
            value: PekwaabFormat.meters(estimate.altitudeGainM)
          )
        }

        Text(
          verbatim: AppLocalization.string(
            "Rolling \(Int(estimate.breakdown.rollingWh)) Wh · Aero \(Int(estimate.breakdown.aeroWh)) Wh · Grade \(Int(estimate.breakdown.gradeWh)) Wh · Aux \(Int(estimate.breakdown.auxWh)) Wh"
          )
        )
        .font(.caption2)
        .foregroundStyle(.secondary)

        if !planner.routeHasAltitude {
          Text("The router returned no altitude, so the estimate assumes a flat road.")
            .font(.caption2)
            .foregroundStyle(.secondary)
        }
        if estimate.socAfterPercent == nil {
          Text("SoC after needs an electric profile with a saved battery capacity and state of charge.")
            .font(.caption2)
            .foregroundStyle(.secondary)
        }
      } else {
        Text(
          planner.estimateNote
            ?? AppLocalization.string("No energy estimate is available for this route.")
        )
          .font(.footnote)
          .foregroundStyle(.secondary)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  @ViewBuilder
  private var chargingCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack {
        Label("Charging plan", systemImage: "bolt.car.fill")
          .font(.headline)
        Spacer()
        if let plan = planner.chargingPlan {
          StatusBadge(
            text: plan.feasible
              ? AppLocalization.string("Feasible")
              : AppLocalization.string("Not feasible"),
            systemImage: plan.feasible ? "checkmark.circle.fill" : "exclamationmark.triangle.fill",
            tint: plan.feasible ? .green : .orange
          )
        }
      }

      if planner.estimate == nil {
        Text("Charging stops need a route energy estimate.")
          .font(.footnote)
          .foregroundStyle(.secondary)
      } else if let plan = planner.chargingPlan {
        if plan.stops.isEmpty {
          Text(
            verbatim: plan.feasible
              ? AppLocalization.string(
                "No charging needed — the route is within the current range."
              )
              : AppLocalization.string(
                "No charging stop could be reached with the current state of charge and reserve."
              )
          )
          .font(.footnote)
          .foregroundStyle(plan.feasible ? .green : .orange)
        } else {
          ForEach(plan.stops) { stop in
            chargingStopRow(stop)
          }
          Text(
            "Total charge time \(PekwaabFormat.duration(plan.totalChargeMinutes * 60))."
          )
            .font(.caption)
            .foregroundStyle(.secondary)
        }
      } else {
        Text(
          planner.chargingNote
            ?? AppLocalization.string("No charging plan is available for this route.")
        )
          .font(.footnote)
          .foregroundStyle(.secondary)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  private func chargingStopRow(_ stop: ChargingStop) -> some View {
    VStack(alignment: .leading, spacing: 4) {
      HStack {
        Text(stop.station.name)
          .font(.subheadline.weight(.semibold))
        Spacer()
        Text(PekwaabFormat.distance(stop.atDistanceM))
          .font(.caption)
          .foregroundStyle(.secondary)
      }
      Text(
        verbatim: AppLocalization.string(
          "\(Int(stop.chargeMinutes.rounded())) min · \(PekwaabFormat.percent(stop.arrivalSocPercent)) → \(PekwaabFormat.percent(stop.departureSocPercent)) SoC · \(PekwaabFormat.power(stop.station.powerKw))"
        )
      )
      .font(.caption)
      .foregroundStyle(.secondary)
    }
    .padding(.vertical, 4)
  }

  @ViewBuilder
  private var trafficCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack {
        Label("Traffic", systemImage: "car.2.fill")
          .font(.headline)
        Spacer()
        if showsCachedTraffic {
          StatusBadge(
            text: AppLocalization.string("Cached"),
            systemImage: "clock.arrow.circlepath",
            tint: .orange
          )
        } else if !planner.traffic.isEmpty {
          Text("\(planner.traffic.count)")
            .font(.caption)
            .foregroundStyle(.secondary)
        }
      }

      if planner.traffic.isEmpty {
        Text("No traffic incidents reported along this route.")
          .font(.footnote)
          .foregroundStyle(.secondary)
      } else {
        ForEach(planner.traffic) { incident in
          HStack(alignment: .top, spacing: 10) {
            Image(systemName: incident.kind.symbolName)
              .font(.subheadline)
              .foregroundStyle(.white)
              .frame(width: 28, height: 28)
              .background(incident.kind.tint, in: Circle())
            VStack(alignment: .leading, spacing: 2) {
              HStack {
                Text(incident.kind.title)
                  .font(.subheadline.weight(.semibold))
                Spacer()
                Text("Severity \(incident.severity)")
                  .font(.caption2)
                  .foregroundStyle(.secondary)
              }
              Text(trafficDetail(incident))
                .font(.caption)
                .foregroundStyle(.secondary)
            }
          }
          .padding(.vertical, 3)
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  private var emptyState: some View {
    VStack(alignment: .leading, spacing: 8) {
      Label("Plan once, keep it offline", systemImage: "arrow.down.circle")
        .font(.headline)
      Text(
        "The last route, its energy estimate, charging stops and traffic snapshot are saved in Application Support. When the API is unreachable the Route tab and CarPlay fall back to that snapshot with a Cached badge and timestamp."
      )
      .font(.footnote)
      .foregroundStyle(.secondary)
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 18))
  }

  @ViewBuilder
  private var freshnessBadge: some View {
    if showsCachedRoute {
      StatusBadge(
        text: AppLocalization.string("Cached \(PekwaabFormat.time(planner.savedAt))"),
        systemImage: "clock.arrow.circlepath",
        tint: .orange
      )
    } else if let savedAt = planner.savedAt {
      StatusBadge(
        text: AppLocalization.string("Updated \(PekwaabFormat.time(savedAt))"),
        systemImage: "checkmark.circle.fill",
        tint: .green
      )
    }
  }

  /// Live data becomes cached data as soon as connectivity is lost; the badges must say so.
  private var showsCachedRoute: Bool {
    planner.isCached || (!state.isOnline && planner.route != nil)
  }

  private var showsCachedTraffic: Bool {
    planner.trafficIsCached || (!state.isOnline && !planner.traffic.isEmpty)
  }

  // MARK: - Search debounce

  private func debouncedSearch() async {
    let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
    guard trimmed.count >= 2 else {
      planner.clearSearch()
      return
    }
    do {
      try await Task.sleep(for: .milliseconds(350))
    } catch {
      return
    }
    guard !Task.isCancelled else { return }
    await planner.search(query: trimmed, bbox: searchBox)
  }

  private var searchBox: BoundingBox? {
    guard let fix = state.lastFix else { return nil }
    return BoundingBox(
      centerLatitude: fix.coordinate.latitude,
      centerLongitude: fix.coordinate.longitude,
      radiusMeters: 30_000
    )
  }

  private var originLabel: String {
    state.lastFix == nil
      ? AppLocalization.string("Origin: waiting for a GPS fix")
      : AppLocalization.string("Origin: current location")
  }

  // MARK: - Map helpers

  private func fitMap(to route: Route) {
    guard let first = route.geometry.first else { return }
    var minLat = first.lat
    var maxLat = first.lat
    var minLon = first.lon
    var maxLon = first.lon
    for point in route.geometry.dropFirst() {
      minLat = min(minLat, point.lat)
      maxLat = max(maxLat, point.lat)
      minLon = min(minLon, point.lon)
      maxLon = max(maxLon, point.lon)
    }
    let center = CLLocationCoordinate2D(
      latitude: (minLat + maxLat) / 2,
      longitude: (minLon + maxLon) / 2
    )
    let span = MKCoordinateSpan(
      latitudeDelta: max((maxLat - minLat) * 1.4, 0.01),
      longitudeDelta: max((maxLon - minLon) * 1.4, 0.01)
    )
    withAnimation(.easeInOut(duration: 0.35)) {
      camera = .region(MKCoordinateRegion(center: center, span: span))
    }
  }

  private func coordinate(of point: GeoPoint) -> CLLocationCoordinate2D {
    coordinate(latitude: point.lat, longitude: point.lon)
  }

  /// The last CoreLocation fix converted to the API's point type.
  private var currentGeoPoint: GeoPoint? {
    state.lastFix.map(geoPoint(of:))
  }

  private func geoPoint(of fix: CLLocation) -> GeoPoint {
    GeoPoint(
      lat: fix.coordinate.latitude,
      lon: fix.coordinate.longitude,
      altitudeM: fix.verticalAccuracy >= 0 ? fix.altitude : nil,
      timestampMs: Int64((fix.timestamp.timeIntervalSince1970 * 1000).rounded())
    )
  }

  private func coordinate(latitude: Double, longitude: Double) -> CLLocationCoordinate2D {
    CLLocationCoordinate2D(latitude: latitude, longitude: longitude)
  }

  private func distance(to place: Place) -> Double? {
    guard let fix = state.lastFix else { return nil }
    return CLLocation(latitude: place.lat, longitude: place.lon).distance(from: fix)
  }

  private func searchResultDetail(_ place: Place) -> String {
    var parts = [place.address ?? place.kind.title]
    if let distance = distance(to: place) {
      parts.append(PekwaabFormat.distance(distance))
    }
    return parts.joined(separator: " · ")
  }

  private func trafficDetail(_ incident: TrafficIncident) -> String {
    var parts: [String] = []
    if let delay = incident.delayS {
      parts.append(
        delay >= 60
          ? AppLocalization.string("\(delay / 60) min delay")
          : AppLocalization.string("\(delay) s delay")
      )
    }
    parts.append(AppLocalization.string("Source: \(incident.source)"))
    return parts.joined(separator: " · ")
  }

  private func noticeCard(_ message: String, systemImage: String, tint: Color) -> some View {
    Label(message, systemImage: systemImage)
      .font(.footnote)
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding()
      .background(tint.opacity(0.12), in: RoundedRectangle(cornerRadius: 16))
  }
}

private struct TrafficMarker: View {
  let incident: TrafficIncident

  var body: some View {
    Image(systemName: incident.kind.symbolName)
      .font(.caption.weight(.bold))
      .foregroundStyle(.white)
      .padding(7)
      .background(incident.kind.tint, in: Circle())
      .overlay(Circle().stroke(.white, lineWidth: 2))
      .shadow(radius: 2)
  }
}
