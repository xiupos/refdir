// swift-tools-version: 6.0

// For xtool: Playgrounds' own manifest needs AppleProductTypes, which only Apple has
import PackageDescription

let package = Package(
    name: "Refdir",
    platforms: [.iOS("26.0")],
    products: [.library(name: "Refdir", targets: ["AppModule"])],
    targets: [
        .target(
            name: "AppModule",
            path: "RefdirApp.swiftpm/Sources",
            swiftSettings: [
                .swiftLanguageMode(.v5),
                .enableUpcomingFeature("BareSlashRegexLiterals"),
            ]
        )
    ]
)
