// swift-tools-version: 6.0

// xtool's manifest, as Playgrounds' needs AppleProductTypes; `Sources` links to the app's
import PackageDescription

let package = Package(
    name: "Refdir",
    platforms: [.iOS("26.0")],
    products: [.library(name: "Refdir", targets: ["AppModule"])],
    targets: [
        .target(
            name: "AppModule",
            path: "Sources",
            swiftSettings: [
                .swiftLanguageMode(.v5),
                .enableUpcomingFeature("BareSlashRegexLiterals"),
            ]
        )
    ]
)
