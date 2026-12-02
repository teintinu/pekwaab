import SwiftUI
import UIKit

/// Bluetooth LE OBD-II screen: scan/connect, live gauges and stored trouble codes.
struct OBD2View: View {
  @EnvironmentObject private var obd2: OBD2State

  var body: some View {
    NavigationStack {
      ScrollView {
        VStack(spacing: 16) {
          statusCard
          adaptersCard
          telemetryCard
          diagnosticsCard
          if let error = obd2.errorMessage {
            noticeCard(error, systemImage: "exclamationmark.triangle.fill", tint: .red)
          }
          caveatCard
        }
        .padding()
      }
      .background(Color(uiColor: .systemGroupedBackground))
      .navigationTitle("OBD-II")
    }
  }

  private var statusCard: some View {
    VStack(alignment: .leading, spacing: 12) {
      HStack(spacing: 8) {
        stateBadge
        Spacer()
        if obd2.isConnecting || obd2.isReadingDTCs {
          ProgressView()
            .controlSize(.small)
        }
      }

      if let adapter = obd2.adapterName {
        VStack(alignment: .leading, spacing: 2) {
          Text("Adapter")
            .font(.caption2)
            .foregroundStyle(.secondary)
          Text(adapter)
            .font(.subheadline.weight(.semibold))
        }
      } else {
        Text(obd2.statusMessage)
          .font(.footnote)
          .foregroundStyle(.secondary)
      }

      if let identifier = obd2.lastPeripheralIdentifier {
        VStack(alignment: .leading, spacing: 2) {
          Text("Saved adapter for reconnect")
            .font(.caption2)
            .foregroundStyle(.secondary)
          Text(obd2.lastAdapterName ?? AppLocalization.string("Unknown adapter"))
            .font(.caption)
          Text(identifier.uuidString)
            .font(.caption2.monospaced())
            .foregroundStyle(.secondary)
            .lineLimit(1)
            .minimumScaleFactor(0.7)
        }
      }

      actions
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(
      Color(uiColor: .secondarySystemGroupedBackground),
      in: RoundedRectangle(cornerRadius: 18)
    )
  }

  @ViewBuilder
  private var stateBadge: some View {
    if obd2.isConnected {
      StatusBadge(
        text: AppLocalization.string("Connected"),
        systemImage: "checkmark.circle.fill",
        tint: .green
      )
    } else if obd2.isConnecting {
      StatusBadge(
        text: AppLocalization.string("Connecting"),
        systemImage: "arrow.triangle.2.circlepath",
        tint: .orange
      )
    } else if obd2.isScanning {
      StatusBadge(
        text: AppLocalization.string("Scanning"),
        systemImage: "antenna.radiowaves.left.and.right",
        tint: .blue
      )
    } else {
      StatusBadge(
        text: AppLocalization.string("Not connected"),
        systemImage: "bolt.slash.fill"
      )
    }
  }

  @ViewBuilder
  private var actions: some View {
    if obd2.isConnected {
      Button("Disconnect", role: .destructive) {
        obd2.disconnect()
      }
      .buttonStyle(.bordered)
    } else {
      HStack(spacing: 10) {
        Button(
          obd2.isScanning
            ? AppLocalization.string("Stop scan")
            : AppLocalization.string("Scan")
        ) {
          if obd2.isScanning {
            obd2.stopScan()
          } else {
            obd2.startScan()
          }
        }
        .buttonStyle(.borderedProminent)
        .disabled(obd2.isConnecting)

        if obd2.lastPeripheralIdentifier != nil {
          Button("Reconnect last") {
            obd2.reconnectLastAdapter()
          }
          .buttonStyle(.bordered)
          .disabled(obd2.isConnecting)
        }
      }
    }
  }

  private var adaptersCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      Label("Adapters", systemImage: "antenna.radiowaves.left.and.right")
        .font(.headline)

      if obd2.adapters.isEmpty {
        Text(
          verbatim: obd2.isScanning
            ? AppLocalization.string(
              "Searching for ELM327, OBD and V-Link Bluetooth LE adapters…"
            )
            : AppLocalization.string("Scan to find a Bluetooth LE OBD-II adapter.")
        )
        .font(.footnote)
        .foregroundStyle(.secondary)
      } else {
        ForEach(Array(obd2.adapters.enumerated()), id: \.element.id) { index, adapter in
          if index > 0 {
            Divider()
          }
          Button {
            obd2.connect(adapter)
          } label: {
            HStack(spacing: 8) {
              VStack(alignment: .leading, spacing: 2) {
                Text(adapter.name)
                  .font(.subheadline.weight(.semibold))
                  .foregroundStyle(.primary)
                Text(adapter.id.uuidString)
                  .font(.caption2.monospaced())
                  .foregroundStyle(.secondary)
                  .lineLimit(1)
                  .minimumScaleFactor(0.7)
              }
              Spacer()
              if let rssi = adapter.rssi {
                Text("\(rssi) dBm")
                  .font(.caption)
                  .foregroundStyle(.secondary)
              }
              Image(systemName: "chevron.right")
                .font(.caption)
                .foregroundStyle(.tertiary)
            }
            .contentShape(Rectangle())
          }
          .buttonStyle(.plain)
          .disabled(obd2.isConnecting || obd2.isConnected)
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(
      Color(uiColor: .secondarySystemGroupedBackground),
      in: RoundedRectangle(cornerRadius: 18)
    )
  }

  private var telemetryCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack {
        Label("Live telemetry", systemImage: "gauge.with.dots.needle.67percent")
          .font(.headline)
        Spacer()
        if let updated = obd2.updatedAt {
          Text(PekwaabFormat.time(updated))
            .font(.caption2)
            .foregroundStyle(.secondary)
        }
      }

      if obd2.serverProfileNotConfigured {
        Label("server profile not configured", systemImage: "exclamationmark.icloud")
          .font(.caption2)
          .foregroundStyle(.secondary)
      } else if let synced = obd2.lastTelemetrySyncAt {
        Label("SoC synced \(PekwaabFormat.time(synced))", systemImage: "checkmark.icloud")
          .font(.caption2)
          .foregroundStyle(.secondary)
      }

      LazyVGrid(
        columns: [GridItem(.flexible(), spacing: 12), GridItem(.flexible(), spacing: 12)],
        spacing: 12
      ) {
        MetricCard(
          icon: "speedometer",
          title: AppLocalization.string("Speed"),
          value: format(obd2.speedKmh, "%.0f km/h")
        )
        MetricCard(
          icon: "gauge.with.dots.needle.67percent",
          title: AppLocalization.string("Engine speed"),
          value: format(obd2.rpm, "%.0f rpm")
        )
        MetricCard(
          icon: "fuelpump.fill",
          title: AppLocalization.string("Fuel level"),
          value: format(obd2.fuelPercent, "%.0f %%")
        )
        MetricCard(
          icon: "thermometer.medium",
          title: AppLocalization.string("Coolant"),
          value: format(obd2.coolantC, "%.0f °C")
        )
        MetricCard(
          icon: "bolt.car.fill",
          title: AppLocalization.string("Battery"),
          value: format(obd2.voltage, "%.1f V")
        )
        MetricCard(
          icon: "battery.75",
          title: AppLocalization.string("Battery SoC"),
          value: format(obd2.batterySocPercent, "%.0f %%")
        )
        MetricCard(
          icon: "car.fill",
          title: AppLocalization.string("Adapter"),
          value: obd2.isConnected
            ? AppLocalization.string("Live")
            : PekwaabFormat.dash
        )
      }

      if !obd2.isConnected {
        Text("Connect an adapter to see live values. A vehicle may not expose every PID; a dash means NO DATA.")
          .font(.caption2)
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

  private var diagnosticsCard: some View {
    VStack(alignment: .leading, spacing: 10) {
      Label("Diagnostics", systemImage: "wrench.and.screwdriver.fill")
        .font(.headline)

      Text("Reads mode 03 (stored diagnostic trouble codes) from the engine ECU.")
        .font(.caption)
        .foregroundStyle(.secondary)

      Button {
        Task { await obd2.refreshDTCs() }
      } label: {
        HStack {
          if obd2.isReadingDTCs {
            ProgressView()
              .controlSize(.small)
          }
          Text("Read stored trouble codes")
        }
      }
      .buttonStyle(.bordered)
      .disabled(!obd2.isConnected || obd2.isReadingDTCs)

      if obd2.hasReadDTCs {
        if obd2.dtcs.isEmpty {
          Label("No stored trouble codes.", systemImage: "checkmark.seal.fill")
            .font(.footnote)
            .foregroundStyle(.green)
        } else {
          VStack(alignment: .leading, spacing: 4) {
            ForEach(obd2.dtcs, id: \.self) { code in
              Label(code, systemImage: "exclamationmark.triangle.fill")
                .font(.body.monospaced())
                .foregroundStyle(.orange)
            }
          }
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(
      Color(uiColor: .secondarySystemGroupedBackground),
      in: RoundedRectangle(cornerRadius: 18)
    )
  }

  private var caveatCard: some View {
    VStack(alignment: .leading, spacing: 6) {
      Label("Bluetooth LE only", systemImage: "info.circle")
        .font(.footnote.weight(.medium))
      Text(
        "Pekwaab talks to Bluetooth LE (4.0+) ELM327 adapters. Classic ELM327 adapters use Bluetooth SPP, which iOS apps can only reach through an MFi-certified accessory."
      )
      .font(.caption2)
      .foregroundStyle(.secondary)
      Text("No background Bluetooth mode is enabled: telemetry runs only while the app is open.")
        .font(.caption2)
        .foregroundStyle(.secondary)
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding()
    .background(Color.blue.opacity(0.08), in: RoundedRectangle(cornerRadius: 16))
  }

  private func noticeCard(_ message: String, systemImage: String, tint: Color) -> some View {
    Label(message, systemImage: systemImage)
      .font(.footnote)
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding()
      .background(tint.opacity(0.12), in: RoundedRectangle(cornerRadius: 16))
  }

  private func format(_ value: Double?, _ pattern: String.LocalizationValue) -> String {
    guard let value else { return PekwaabFormat.dash }
    return String(
      format: AppLocalization.string(pattern),
      locale: AppLocalization.locale,
      value
    )
  }
}
