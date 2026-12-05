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

# Bundle the GNOME app into dist/, with flatpak-builder and GNOME's SDK
gtk-flatpak:
    flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    flatpak-builder --user --force-clean --disable-rofiles-fuse --install-deps-from=flathub --state-dir=build/flatpak/state --repo=build/flatpak/repo build/flatpak/app gtk/net.xiupos.Refdir.yml
    mkdir -p dist && flatpak build-bundle build/flatpak/repo dist/net.xiupos.Refdir.flatpak net.xiupos.Refdir

# Package the command and the GNOME app as a .deb into dist/; it needs what this Debian or Ubuntu has, or newer
gtk-deb:
    #!/usr/bin/env bash
    set -euo pipefail
    rm -rf build/deb && mkdir -p build/deb/debian build/deb/root/DEBIAN dist
    meson setup build/deb/meson gtk --prefix=/usr --buildtype=release
    DESTDIR="$PWD/build/deb/root" meson install -C build/deb/meson
    # A stub, as dpkg-shlibdeps reads debian/control
    printf 'Source: refdir\n\nPackage: refdir\nArchitecture: any\n' > build/deb/debian/control
    depends=$(cd build/deb && dpkg-shlibdeps -O root/usr/bin/* | sed 's/^shlibs:Depends=//')
    arch=$(dpkg --print-architecture)
    cat > build/deb/root/DEBIAN/control <<EOF
    Package: refdir
    Version: {{version}}-1
    Architecture: $arch
    Maintainer: xiupos <me@xiupos.net>
    Depends: $depends
    Homepage: https://github.com/xiupos/refdir
    Description: Keep a library of references as a folder of files
    EOF
    dpkg-deb --root-owner-group --build build/deb/root dist/refdir_{{version}}-1_$arch.deb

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

# Build an unsigned .ipa, for sideloading, into dist/ (macOS only)
ios-ipa:
    #!/usr/bin/env bash
    set -euo pipefail
    root=$PWD
    rm -rf build/ios && mkdir -p build/ios/Payload dist
    cd ios/RefdirApp.swiftpm
    xcodebuild archive -scheme Refdir -destination generic/platform=iOS -archivePath "$root/build/ios/Refdir.xcarchive" CODE_SIGNING_ALLOWED=NO
    cd "$root/build/ios"
    cp -R Refdir.xcarchive/Products/Applications/*.app Payload/
    zip -qr "$root/dist/Refdir.ipa" Payload

version := `sed -n "s/^project('refdir', version: '\([^']*\)'.*/\1/p" gtk/meson.build`
