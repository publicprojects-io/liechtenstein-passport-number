// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "liechtenstein-passport-number-with-swift",
    platforms: [.macOS(.v10_15), .iOS(.v13), .tvOS(.v13), .watchOS(.v6)],
    products: [
        .library(name: "PublicProjectsLiechtensteinPassportNumber", targets: ["PublicProjectsLiechtensteinPassportNumber"]),
    ],
    targets: [
        .target(name: "PublicProjectsLiechtensteinPassportNumber", path: "implementations/swift/Sources/PublicProjectsLiechtensteinPassportNumber"),
        .testTarget(name: "PublicProjectsLiechtensteinPassportNumberTests", dependencies: ["PublicProjectsLiechtensteinPassportNumber"], path: "implementations/swift/Tests/PublicProjectsLiechtensteinPassportNumberTests"),
    ]
)
