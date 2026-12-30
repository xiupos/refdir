# Refdir

A file-based reference library. It is a folder of BibTeX entries and their PDFs, with no database, so any sync can carry it.

| | |
|---|---|
| [spec](spec/FORMAT.md) | The format |
| [refdir](refdir) | The command (Rust) |
| [gtk](gtk) | The GNOME app (Rust, GTK 4, libadwaita) |
| [ios](ios/RefdirApp.swiftpm) | The iPhone and iPad app (SwiftUI) |

## Usage

Papers come from [INSPIRE-HEP](https://inspirehep.net) or doi.org, PDFs from arXiv.

```sh
export REFDIR=~/library
refdir add 1207.7214 Maldacena:1997re --pdf
refdir find maldacena 1997
refdir open Maldacena:1997re
refdir bib main.aux > refs.bib    # adds the cited keys the library lacks
```

`refdir --help` has the rest. The exit status is 1 if something was not found or done, and 2 if the command could not run.

## Installing

[Releases](https://github.com/xiupos/refdir/releases) have a Flatpak bundle, a `.deb` for Debian 13, Ubuntu 26.04, or newer, and an unsigned `.ipa` to sideload.

## Building

Rust 1.93+. The app needs GTK 4.12+ and libadwaita 1.7+.

```sh
cargo install --path refdir                                # the command only
meson setup gtk/build gtk && meson install -C gtk/build    # both, with desktop files
```

`just test` checks both crates and the iOS app against the spec.

## License

[MIT](LICENSE)
