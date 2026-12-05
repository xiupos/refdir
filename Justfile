# Check the crates and the iOS app against spec/cases.json
test: rust-test ios-test

# The crates' tests, including spec/cases.json, and clippy
rust-test:
    cargo test && cargo clippy --all-targets

# The library and the command alone, without GTK
cli-test:
    cargo test -p refdir && cargo clippy -p refdir --all-targets

# The iOS app's core, run against spec/cases.json on Linux
ios-test:
    swiftc -parse-as-library ios/RefdirApp.swiftpm/Sources/Core.swift -o /tmp/refdir-ios-test && /tmp/refdir-ios-test
    swiftc -parse-as-library -typecheck ios/RefdirApp.swiftpm/Sources/Core.swift ios/RefdirApp.swiftpm/Sources/Fetch.swift

# Run the GNOME app
gtk-run:
    cargo run -p refdir-gtk

# Install the command and the GNOME app, with its icon, desktop entry, and services
gtk-install prefix="~/.local":
    if [ -d gtk/build ]; then meson configure gtk/build --prefix {{prefix}}; else meson setup gtk/build gtk --prefix {{prefix}}; fi
    meson install -C gtk/build
