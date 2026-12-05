# Test the crates and the iOS app against spec/cases.json
test: rust-test ios-test

# Test the crates, including spec/cases.json, and run clippy
rust-test:
    cargo test && cargo clippy --all-targets

# Test the library and the command alone, without GTK
cli-test:
    cargo test -p refdir && cargo clippy -p refdir --all-targets

# Run the GNOME app
gtk-run:
    cargo run -p refdir-gtk

# Install the command and the GNOME app, with its icon, desktop entry, and services
gtk-install prefix="~/.local":
    if [ -d gtk/build ]; then meson configure gtk/build --prefix {{prefix}}; else meson setup gtk/build gtk --prefix {{prefix}}; fi
    meson install -C gtk/build

# Test the iOS app's core against spec/cases.json, and type-check its network, on Linux
ios-test:
    swiftc -parse-as-library ios/RefdirApp.swiftpm/Sources/Core.swift -o /tmp/refdir-ios-test && /tmp/refdir-ios-test
    swiftc -parse-as-library -typecheck ios/RefdirApp.swiftpm/Sources/Core.swift ios/RefdirApp.swiftpm/Sources/Fetch.swift

# Build the iOS app with xtool, into ios-xtool/xtool/
ios-xtool:
    cd ios-xtool && xtool dev build

# Build the Playgrounds project with Xcode, as the iPad does (macOS only)
ios-xcode:
    cd ios/RefdirApp.swiftpm && xcodebuild build -scheme "Refdir" -destination generic/platform=iOS CODE_SIGNING_ALLOWED=NO
