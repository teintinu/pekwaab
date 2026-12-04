import MapScreen
import SwiftUI

struct MapScreenRootView: View {
    @ObservedObject var model: MapScreenViewModel

    var body: some View {
        let view = model.view
        ZStack(alignment: .topLeading) {
            MapStubView(view: view)
                .ignoresSafeArea()

            instruction(view.instruction)
                .padding(.top, 12)
                .padding(.leading, 12)

            VStack {
                Spacer()
                HStack(alignment: .bottom) {
                    leftPanel(view)
                    Spacer()
                    rightPanel(view.stats)
                }
                .padding(.horizontal, 12)
                .padding(.bottom, 12)
            }

            VStack {
                Spacer()
                HStack {
                    Spacer()
                    SpeedBadgeView(speed: view.speed)
                }
                .padding(.trailing, 18)
                .padding(.bottom, 118)
            }
        }
    }

    private func instruction(_ instruction: InstructionView) -> some View {
        HStack(spacing: 12) {
            Text("↑").font(.system(size: 28, weight: .bold))
            VStack(alignment: .leading, spacing: 2) {
                Text(instruction.distance).font(.system(size: 22, weight: .bold))
                Text(instruction.street).foregroundColor(.cyan).font(.system(size: 14, weight: .semibold))
            }
        }
        .foregroundColor(.white)
        .padding(.horizontal, 18)
        .padding(.vertical, 12)
        .background(Color(red: 0.04, green: 0.07, blue: 0.13).opacity(0.92))
        .clipShape(RoundedRectangle(cornerRadius: 16))
    }

    private func leftPanel(_ view: MapScreen.MapScreenView) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach(view.actions.filter { $0.id != "recenter" }) { action in
                if action.id == "sound" {
                    AutoDismissButton(
                        label: action.label,
                        pressed: view.sound.visible,
                        progress: view.sound.progress
                    ) {
                        model.dispatch(.toggleSound)
                    }
                } else {
                    Button(action.label) {
                        switch action.id {
                        case "pause": model.dispatch(.togglePause)
                        case "follow": model.dispatch(.toggleFollow)
                        case "night": model.dispatch(.toggleNight)
                        default: break
                        }
                    }
                    .buttonStyle(.bordered)
                }
            }
        }
        .padding(10)
        .background(Color(.systemBackground).opacity(0.95))
        .clipShape(RoundedRectangle(cornerRadius: 16))
    }

    private func rightPanel(_ stats: [StatView]) -> some View {
        LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 6) {
            ForEach(stats) { stat in
                VStack(alignment: .leading, spacing: 1) {
                    Text(stat.value).font(.system(size: 15, weight: .semibold))
                    Text(stat.label).font(.system(size: 10)).foregroundColor(.secondary)
                }
            }
        }
        .padding(10)
        .background(Color(.systemBackground).opacity(0.95))
        .clipShape(RoundedRectangle(cornerRadius: 16))
    }
}
