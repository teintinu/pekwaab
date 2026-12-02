import PekwaabClient
import SwiftUI

struct HazardsView: View {
  @EnvironmentObject private var state: AppState

  var body: some View {
    NavigationStack {
      List {
        if state.pendingReportCount > 0 {
          Section {
            HStack {
              Label(
                "\(state.pendingReportCount) reports queued",
                systemImage: "tray.and.arrow.up.fill"
              )
              Spacer()
              if state.isFlushingReports {
                ProgressView()
                  .controlSize(.small)
              }
            }
            Text("Queued reports upload oldest-first when the backend is reachable.")
              .font(.caption)
              .foregroundStyle(.secondary)
          }
        }

        if let notice = state.hazardNotice {
          Section {
            Label(notice, systemImage: "checkmark.circle.fill")
              .foregroundStyle(.green)
          }
        }

        if let error = state.hazardsError {
          Section {
            Label(error, systemImage: "exclamationmark.triangle.fill")
              .foregroundStyle(.orange)
          }
        }

        Section {
          if state.hazards.isEmpty {
            Text(
              verbatim: state.isRefreshingHazards
                ? AppLocalization.string("Looking for hazards nearby…")
                : AppLocalization.string("No hazards reported within 2 km.")
            )
            .foregroundStyle(.secondary)
          } else {
            ForEach(state.hazards) { hazard in
              HazardRow(hazard: hazard)
            }
          }
        } header: {
          HStack {
            Text("Within 2 km")
            Spacer()
            if state.hazardsIsCached {
              Text("Cached \(PekwaabFormat.time(state.hazardsUpdatedAt))")
                .foregroundStyle(.orange)
            } else if let updated = state.hazardsUpdatedAt {
              Text("Updated \(PekwaabFormat.time(updated))")
            }
          }
        } footer: {
          Text(
            "Cached hazards stay available offline. New reports are queued; votes need a connection."
          )
        }
      }
      .navigationTitle("Hazards")
      .refreshable {
        await state.refreshHazards()
      }
      .task {
        if state.hazards.isEmpty {
          await state.refreshHazards()
        }
      }
      .toolbar {
        ToolbarItem(placement: .topBarLeading) {
          Button {
            Task { await state.refreshHazards() }
          } label: {
            Label("Refresh", systemImage: "arrow.clockwise")
          }
          .disabled(state.isRefreshingHazards)
        }

        ToolbarItem(placement: .topBarTrailing) {
          Menu {
            ForEach(HazardKind.reportOrder, id: \.self) { kind in
              Button {
                Task { await state.reportHazard(kind: kind) }
              } label: {
                Label(kind.title, systemImage: kind.symbolName)
              }
            }
          } label: {
            if state.isReportingHazard {
              ProgressView()
            } else {
              Label("Report", systemImage: "plus.circle.fill")
            }
          }
          .disabled(state.isReportingHazard)
        }
      }
    }
  }
}

private struct HazardRow: View {
  @EnvironmentObject private var state: AppState
  let hazard: Hazard

  var body: some View {
    HStack(alignment: .top, spacing: 12) {
      Image(systemName: hazard.kind.symbolName)
        .font(.headline)
        .foregroundStyle(.white)
        .frame(width: 34, height: 34)
        .background(hazard.kind.tint, in: Circle())

      VStack(alignment: .leading, spacing: 6) {
        HStack {
          Text(hazard.kind.title)
            .font(.headline)
          Spacer()
          if let distance = state.distanceMeters(to: hazard) {
            Text(PekwaabFormat.distance(distance))
              .font(.subheadline)
              .foregroundStyle(.secondary)
          }
        }

        Text(
          verbatim: AppLocalization.string(
            "Confidence \(PekwaabFormat.percent(hazard.confidence * 100)) · \(hazard.confirmations) confirm · \(hazard.denials) deny"
          )
        )
        .font(.caption)
        .foregroundStyle(.secondary)

        HStack(spacing: 16) {
          Button {
            Task { await state.vote(hazard, .confirm) }
          } label: {
            Label("Confirm", systemImage: "hand.thumbsup")
          }
          Button {
            Task { await state.vote(hazard, .deny) }
          } label: {
            Label("Deny", systemImage: "hand.thumbsdown")
          }
          if state.votingHazardIDs.contains(hazard.id) {
            ProgressView()
              .controlSize(.small)
          }
        }
        .buttonStyle(.borderless)
        .font(.caption.weight(.semibold))
        .disabled(!state.isOnline || state.votingHazardIDs.contains(hazard.id))
      }
    }
    .padding(.vertical, 2)
  }
}
