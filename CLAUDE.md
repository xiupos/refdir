# Refdir

A library of references as a folder of BibTeX entries, with a command (`refdir`), a GNOME app
(`refdir-gtk`), and an iOS app. They share the format, not code or design. Each folder has its
own `CLAUDE.md`, with the notes for its part; this one has what they share. The name is Refdir;
`refdir` is the command, the crate, and the folder names.

| Folder | Contents |
|---|---|
| `spec/` | The format (`FORMAT.md`), and its rules as examples (`cases.json`), in no particular language |
| `refdir/` | The crate `refdir`: the library, the reference implementation of the format, and the command |
| `gtk/` | The crate `refdir-gtk`: the GNOME app, on the library |
| `ios/` | The iOS and iPadOS app, in Swift: the format implemented again |

## The format

- A change of the format goes into `spec/FORMAT.md` first, with examples in `spec/cases.json`,
  then into the library (`refdir/src/`), then into `ios/RefdirApp.swiftpm/Sources/Core.swift`. The iOS app has
  nothing else to go by: say that it has not caught up, if it has not.
- `just test` runs the crate's tests and the iOS app's against `spec/cases.json`. Run it after
  any change to `spec/`.

## The repository

- One Cargo workspace at the top (`refdir`, `gtk`): one `Cargo.lock`, one `target/`, one
  `rustfmt.toml`. Cargo's commands run from the top: `cargo test`, `cargo clippy --all-targets`,
  and `cargo fmt` check both crates; `-p refdir` the library and the command alone, without GTK.
- Both crates have the workspace's version. Meson (`gtk/meson.build`) builds and installs the
  command and the app, with the app's desktop files.
- **Keep it small** (`wc -l refdir/src/*.rs refdir/tests/*.rs gtk/src/*.rs`), never squeezing
  code to get there.
- `git log --follow` goes back through the move into these folders.
