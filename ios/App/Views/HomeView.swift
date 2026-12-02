import SwiftUI
import UIKit

struct HomeView: View {
  @EnvironmentObject private var state: AppState
  @Environment(\.openURL) private var openURL

  var body: some View {
    NavigationStack {
      ScrollView {
        VStack(spacing: 16) {
          header
          speedCard
          metrics
          estimateCard
          queueCard
          actionButton
          if let message = state.locationMessage {
            noticeCard(message, systemImage: "location.slash")
          }
          if state.locationStatus == .denied || state.locationStatus == .restricted {
            permissionCard
          }
        }
        .padding()
      }
      .background(Color(uiColor: .systemGroupedBackground))
      .navigationTitle("Pekwaab")
      .toolbar {
        ToolbarItem(placement: .topBarTrailing) {
          if !state.isTracking && state.distanceM > 0 {
            Button {
              state.resetTrip()
            } label: {
              Label("Reset trip", systemImage: "arrow.counterclockwise")
            }
          }
        }
      }
    }
  }

  private var header: some View {
    HStack(spacing: 8) {
      StatusBadge(
        text: state.isTracking ? "Tracking" : "Idle",
        systemImage: state.isTracking ? "record.circle.fill" : "pause.circle.fill",
        tint: state.isTracking ? .green : .secondary
      )
      if !state.isOnline {
        StatusBadge(text: "Offline", systemImage: "wifi.slash", tint: .orange)
      }
      Spacer()
      Text(locationSummary)
        .font(.caption)
        .foregroundStyle(.secondary)
    }
  }

  private var locationSummary: String {
    switch state.locationStatus {
    case .authorizedAlways, .authorizedWhenInUse: return "Location on"
    case .notDetermined: return "Location not requested"
    case .denied: return "Location denied"
    case .restricted: return "Location restricted"
    @unknown default: return "Location unknown"
    }
  }

  private var speedCard: some View {
    VStack(spacing: 2) {
      Text(String(format: "%.0f", state.speedKmh))
        .font(.system(size: 84, weight: .bold, design: .rounded))
        .monospacedDigit()
        .foregroundStyle(state.isTracking ? .primary : .secondary)
      Text("km/h")
        .font(.title3.weight(.medium))
        .foregroundStyle(.secondary)
    }
    .frame(maxWidth: .infinity)
    .padding(.vertical, 20)
    .background(
      Color(uiColor: .secondarySystemGroupedBackground),
      in: RoundedRectangle(cornerRadius: 24)
    )
  }

  private var metrics: some View {
    LazyVGrid(
      columns: [GridItem(.flexible(), spacing: 12), GridItem(.flexible(), spacing: 12)],
      spacing: 12
    ) {
      MetricCard(
        icon: "mountain.2.fill",
        title: "Altitude",
        value: state.altitudeM.map { String(format: "%.0f m", $0) } ?? "—"
      )
      MetricCard(
        icon: "map.fill",
        title: "Distance",
        value: PekwaabFormat.distance(state.distanceM)
      )
      let energy = PekwaabFormat.energyMetric(state.estimate)
      MetricCard(icon: energy.icon, title: energy.title, value: energy.value)
      MetricCard(
        icon: "arrow.up.forward",
        title: "Elevation gain",
        value: state.estimate.map { String(format: "%.0f m", $0.altitudeGainM) } ?? "—"
      )
    }
  }

  private var estimateCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack {
        Label("Energy estimate", systemImage: "bolt.fill")
          .font(.headline)
        Spacer()
        if state.estimateIsCached {
          StatusBadge(text: "Cached", systemImage: "clock.arrow.circlepath", tint: .orange)
        } else if !state.isOnline {
          StatusBadge(text: "Offline", systemImage: "wifi.slash", tint: .orange)
        }
      }

      if let estimate = state.estimate {
        if state.estimateIsCached {
          Text("Showing the last cached estimate from \(PekwaabFormat.time(state.estimateUpdatedAt)).")
            .font(.caption)
            .foregroundStyle(.orange)
        }

        HStack {
          labelledValue("Average speed", String(format: "%.0f km/h", estimate.averageSpeedKmh))
          Spacer()
          labelledValue("Climb", String(format: "%.0f m", estimate.altitudeGainM))
        }

        Text(
          "Rolling \(Int(estimate.breakdown.rollingWh)) Wh · Aero \(Int(estimate.breakdown.aeroWh)) Wh · "
            + "Grade \(Int(estimate.breakdown.gradeWh)) Wh · Aux \(Int(estimate.breakdown.auxWh)) Wh"
        )
        .font(.caption2)
        .foregroundStyle(.secondary)

        if let updated = state.estimateUpdatedAt {
          Text("Updated \(PekwaabFormat.time(updated)) · sent every 10 s")
            .font(.caption2)
            .foregroundStyle(.secondary)
        }
      } else if let error = state.estimateError {
        Text(error)
          .font(.footnote)
          .foregroundStyle(.red)
      } else {
        Text(
          state.isTracking
            ? "Collecting GPS fixes… the first estimate needs two points."
            : "Start tracking to get an energy estimate."
        )
        .font(.footnote)
        .foregroundStyle(.secondary)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(
      Color(uiColor: .secondarySystemGroupedBackground),
      in: RoundedRectangle(cornerRadius: 18)
    )
  }

  @ViewBuilder
  private var queueCard: some View {
    if state.pendingReportCount > 0 || state.exhaustedReportCount > 0 {
      VStack(alignment: .leading, spacing: 6) {
        HStack {
          Label(
            "\(state.pendingReportCount) report\(state.pendingReportCount == 1 ? "" : "s") waiting to upload",
            systemImage: "tray.and.arrow.up.fill"
          )
          Spacer()
          if state.isFlushingReports {
            ProgressView()
              .controlSize(.small)
          }
        }
        .font(.footnote.weight(.medium))

        if state.exhaustedReportCount > 0 {
          Text("\(state.exhaustedReportCount) reached the retry limit. Retry or discard them in Settings.")
            .font(.caption)
            .foregroundStyle(.orange)
        }
        if let syncError = state.syncError {
          Text(syncError)
            .font(.caption2)
            .foregroundStyle(.secondary)
            .lineLimit(2)
        }
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding()
      .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 16))
    }
  }

  private var actionButton: some View {
    Button {
      if state.isTracking {
        state.stopTracking()
      } else {
        state.startTracking()
      }
    } label: {
      Label(
        state.isTracking ? "Stop tracking" : "Start tracking",
        systemImage: state.isTracking ? "stop.fill" : "play.fill"
      )
      .font(.headline)
      .frame(maxWidth: .infinity)
      .padding(.vertical, 8)
    }
    .buttonStyle(.borderedProminent)
    .tint(state.isTracking ? .red : .green)
  }

  private var permissionCard: some View {
    VStack(alignment: .leading, spacing: 8) {
      Label("Location permission needed", systemImage: "location.slash.fill")
        .font(.headline)
      Text("Pekwaab needs While Using the App location access to measure speed, altitude and energy.")
        .font(.footnote)
        .foregroundStyle(.secondary)
      Button("Open iOS Settings") {
        if let url = URL(string: UIApplication.openSettingsURLString) {
          openURL(url)
        }
      }
      .buttonStyle(.bordered)
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 16))
  }

  private func labelledValue(_ title: String, _ value: String) -> some View {
    VStack(alignment: .leading, spacing: 2) {
      Text(title)
        .font(.caption2)
        .foregroundStyle(.secondary)
      Text(value)
        .font(.subheadline.weight(.semibold))
        .monospacedDigit()
    }
  }

  private func noticeCard(_ message: String, systemImage: String) -> some View {
    Label(message, systemImage: systemImage)
      .font(.footnote)
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding()
      .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 16))
  }
}
