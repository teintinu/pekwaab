// swift-tools-version: 6.0
import PackageDescription

// The client package is platform-light on purpose: it has no UIKit or SwiftUI imports, so
// `swift build` / `swift test` work on macOS while the same code is linked into the iOS app.
let package = Package(
  name: "PekwaabClient",
  platforms: [
    .iOS(.v17),
    .macOS(.v14),
  ],
  products: [
    .library(name: "PekwaabClient", targets: ["PekwaabClient"]),
  ],
  targets: [
    .target(
      name: "PekwaabClient",
      path: "Sources/PekwaabClient"
    ),
    .testTarget(
      name: "PekwaabClientTests",
      dependencies: ["PekwaabClient"],
      path: "Tests/PekwaabClientTests"
    ),
  ],
  swiftLanguageModes: [.v6]
)
