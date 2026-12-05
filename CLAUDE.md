# Refdir

References as a folder of BibTeX entries: a command (`refdir`), a GNOME app (`refdir-gtk`), an iOS app. They share the format, not code or design. Each folder has its own `CLAUDE.md`. The name is Refdir; `refdir` is the command, the crate, and the folders.

| Folder | |
|---|---|
| `spec/` | The format (`FORMAT.md`) and its rules as examples (`cases.json`) |
| `refdir/` | The library (the reference) and the command |
| `gtk/` | The GNOME app, on the library |
| `ios/` | The iOS app, the format implemented again in Swift |

- A change of the format goes into `spec/FORMAT.md` with cases, then `refdir/src/`, then `ios/RefdirApp.swiftpm/Sources/Core.swift`. Say if the iOS app has not caught up.
- `just test` runs the crates' and the iOS app's tests. Run it after any change to `spec/`.
- One Cargo workspace: `cargo test`, `cargo clippy --all-targets`, `cargo fmt` from the top; `-p refdir` without GTK. Both crates have the workspace's version. Meson (`gtk/meson.build`) installs the command and the app.
- A release: the version in `Cargo.toml`, `gtk/meson.build`, and the metainfo's `<releases>`, then a tag `vX.Y.Z`. `.github/workflows/release.yml` makes the release from `just gtk-flatpak`, `gtk-deb`, and `ios-ipa`.
- Keep it small (`wc -l refdir/src/*.rs refdir/tests/*.rs gtk/src/*.rs`), never by squeezing code.
- `git log --follow` goes back through the move into these folders.
