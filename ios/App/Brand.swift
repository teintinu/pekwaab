import SwiftUI

/// Pekwaab identity colors. Keep the values in sync with `brand/` and web/src/styles/brand.css.
enum PekwaabBrand {
  static let forest = Color(red: 0.106, green: 0.302, blue: 0.243)
  static let forestDark = Color(red: 0.067, green: 0.200, blue: 0.161)
  static let forestLight = Color(red: 0.239, green: 0.600, blue: 0.490)
  static let terracotta = Color(red: 0.784, green: 0.427, blue: 0.267)
  static let terracottaLight = Color(red: 0.878, green: 0.490, blue: 0.322)
  static let sand = Color(red: 0.957, green: 0.949, blue: 0.925)
  static let ink = Color(red: 0.094, green: 0.141, blue: 0.125)
}

extension Color {
  static let pekwaabForest = PekwaabBrand.forest
  static let pekwaabTerracotta = PekwaabBrand.terracotta
  static let pekwaabSand = PekwaabBrand.sand
}
