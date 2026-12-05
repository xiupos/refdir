# Refdir

A file-based reference library. Each entry is a folder named by its citation key, with its BibTeX in `entry.bib` and its PDFs beside it. No database: any sync can carry the library, and the command, the GNOME app, and the iOS app open the same one.

| Folder | |
|---|---|
| [spec](spec) | The format ([FORMAT.md](spec/FORMAT.md)) and its test cases |
| [refdir](refdir) | The library and the `refdir` command (Rust) |
| [gtk](gtk) | For GNOME (Rust, GTK 4, libadwaita) |
| [ios](ios/RefdirApp.swiftpm) | For iPhone and iPad (SwiftUI, Swift Playgrounds) |

## Usage

Papers come from [INSPIRE-HEP](https://inspirehep.net) (or doi.org) by arXiv number, DOI, texkey, or link; PDFs from arXiv. Anything else is added as BibTeX.

```sh
refdir add 1207.7214 Maldacena:1997re 10.1103/PhysRevD.49.6587 --pdf
refdir add books.bib              # - reads standard input
refdir bib main.aux > refs.bib    # adds the cited keys the library lacks
refdir update                     # shows what INSPIRE has changed
refdir update --write Old:2012    # keeps the key, tags, and note
refdir check                      # duplicates, missing titles, sync conflicts
refdir ls
refdir find maldacena 1997
refdir tag Maldacena:1997re +to-read
refdir tags --rename to-read reading   # --remove TAG
refdir open Maldacena:1997re
```

The library is `--library DIR` or `$REFDIR`. Exit status: 0; 1 if something was not found or done; 2 if the command could not run.

`refdir-gtk` does the same for GNOME, and answers GNOME Shell's search when installed with Meson.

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
