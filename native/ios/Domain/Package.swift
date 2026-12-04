// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "MapScreenDomain",
    platforms: [.macOS(.v13), .iOS(.v16)],
    products: [
        .library(name: "MapScreen", targets: ["MapScreen"]),
    ],
    targets: [
        .target(name: "MapScreen"),
        .testTarget(name: "MapScreenTests", dependencies: ["MapScreen"]),
    ]
)
