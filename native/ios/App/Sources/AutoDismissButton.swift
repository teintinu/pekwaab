import MapScreen
import SwiftUI

/// Button whose border is the auto-close progress ring (same contract as the
/// PWA `AutoDismissButton`).
struct AutoDismissButton: View {
    let label: String
    let pressed: Bool
    let progress: Double
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            ZStack {
                RoundedRectangle(cornerRadius: 10)
                    .stroke(Color.secondary.opacity(0.35), lineWidth: 3)
                RoundedRectangle(cornerRadius: 10)
                    .trim(from: 0, to: max(0, min(progress, 1)))
                    .stroke(Color.cyan, style: StrokeStyle(lineWidth: 3, lineCap: .round))
                    .rotationEffect(.degrees(-90))
                Text(label).font(.system(size: 13, weight: .semibold))
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
            }
            .frame(width: 92, height: 38)
        }
        .buttonStyle(.plain)
        .background(pressed ? Color.cyan.opacity(0.2) : Color.clear)
        .clipShape(RoundedRectangle(cornerRadius: 10))
    }
}

struct SpeedBadgeView: View {
    let speed: SpeedView

    var body: some View {
        ZStack {
            Circle().fill(Color(red: 0.04, green: 0.07, blue: 0.13))
                .frame(width: 84, height: 84)
            VStack(spacing: 0) {
                Text(speed.value).font(.system(size: 28, weight: .bold)).foregroundColor(.white)
                Text(speed.unit).font(.system(size: 10)).foregroundColor(.gray)
            }
        }
        .overlay(Circle().stroke(Color(.systemGray5), lineWidth: 4))
    }
}
