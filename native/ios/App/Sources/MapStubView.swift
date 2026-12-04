import MapScreen
import SwiftUI

/// Stub map: the real MapLibre-iOS adapter is a later Task. Draws the route as
/// a vertical street with the vehicle near the bottom center, matching the view
/// model anchor.
struct MapStubView: View {
    let view: MapScreenView

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            ZStack {
                (view.map.style == .night ? Color(red: 0.04, green: 0.07, blue: 0.13) : Color(red: 0.86, green: 0.92, blue: 0.98))
                    .ignoresSafeArea()

                Path { path in
                    path.move(to: CGPoint(x: size.width / 2, y: 0))
                    path.addLine(to: CGPoint(x: size.width / 2, y: size.height))
                }
                .stroke(Color(red: 0.05, green: 0.65, blue: 0.91), lineWidth: 5)

                vehicle(size)
            }
        }
    }

    private func vehicle(_ size: CGSize) -> some View {
        let x = size.width / 2
        let y = size.height * 0.78
        return ZStack {
            Circle().fill(Color.white).frame(width: 38, height: 38)
                .shadow(color: .black.opacity(0.25), radius: 2, y: 1)
            Image(systemName: "location.north.fill")
                .foregroundColor(Color(red: 0.05, green: 0.65, blue: 0.91))
                .font(.system(size: 18, weight: .bold))
        }
        .position(x: x, y: y)
    }
}
