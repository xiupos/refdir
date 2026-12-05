# iOS app

SwiftUI, Swift Playgrounds on an iPad; no Mac, no Xcode. It implements `../../spec/FORMAT.md` again, with `../../refdir/src/` as the rule where the format says nothing, and does what the GNOME app does in the platform's way. Reasons that do not depend on the platform: `../../refdir/CLAUDE.md`. Commands run from this folder.

- Four files in `Sources/`, no subfolders. `Core.swift` is the format, Foundation only, with the tests; `Fetch.swift` the network. No browsing of INSPIRE, no response cache, no TeX in a web view.
- Test on Linux; `xtool dev build` in `..` builds the whole app (needs xtool's iOS SDK, `xtool sdk install`); `just ios-xcode` builds this project as Playgrounds does, on macOS and in CI; the rest needs the iPad:

  ```sh
  swiftc -parse-as-library Sources/Core.swift -o /tmp/refdir-ios-test && /tmp/refdir-ios-test
  swiftc -parse-as-library -typecheck Sources/Core.swift Sources/Fetch.swift
  swiftc -frontend -parse Sources/App.swift Sources/Entry.swift   # syntax only
  ```
- iOS 26, Swift 5 mode, English UI. Fixed: the name, bundle ID `net.xiupos.refdir`, team ID, blue accent. The AppIcon is made from refdir's SVG with `rsvg-convert` and ImageMagick: on white; on none, blues a step lighter, for dark; grey on none for tinted.

## Environment

- Syncthing shares `ios/` with the iPad; `../.stignore` keeps Playgrounds' build files there. Nothing may need a file outside this folder.
- `Package.swift` is Playgrounds': change it only as its settings would, except `additionalInfoPlistContentFilePath: "Info.plist"`. One target, `path: "."`. No packages, no extensions.
- `../Package.swift` and `../xtool.yml` are xtool's, kept off the iPad by `../.stignore`. Keep their platform, language mode, features, and bundle ID in step with Playgrounds'.
- `Info.plist`: `ITSAppUsesNonExemptEncryption` = `false` (only system HTTPS), and `NSUserActivityTypes` with `com.apple.corespotlightitem`, without which SwiftUI may not pass on a Spotlight result. Playgrounds may drop the line that merges it: check before uploading.
- `*.sync-conflict-*` files in `Sources/` cause "invalid redeclaration": delete them.

## Core

- `BibReader` reads as biblatex's raw parser does: values as written, field names as written, the type in lower case, `@string`/`@comment`/`@preamble` skipped. The `bibtex` cases hold it to refdir's.
- A method hides a global function of the same base name in its type: hence `refdirFiles`, and `addEntry` apart from `Store.add`.
- Plain text is our own `TeX`, held to techxt by the `plain` cases.

## UI

- Places: a `Section` for each namespace. A tag's row is in `AnyView`: in `Section`s made by a `ForEach`, rows from a func or a `View` struct lose every other one after the first `Section` (`Text`, `Label`, and `AnyView` do not).
- Rows are made when the library is read, off the main thread: plain titles and PDFs are not worked out while scrolling. Each `Row` has sort keys for every order (`SortKey`, refdir's `sort`).
- The library is read on opening, after every change, on pull to refresh, and on becoming active (synced changes). A read overtaken by a newer one is dropped.
- `Store.edit` reads `entry.bib` from disk first, so two quick changes do not undo each other.
- The note saves on losing focus and when the page goes; each entry's page has `.id(key)`.
- The folder is a security-scoped bookmark; its path changes on iOS. iCloud leaves `.<name>.icloud` for evicted files: `downloadEvicted` asks for such `entry.bib`s.
- PDFs open in `QLPreviewController` from UIKit (`quickLookPreview` cannot allow editing), saving markup into the file. From the list, Quick Look gets the list's PDFs, so a swipe moves on. Read on the entry's page uses "Open in" (`UIDocumentInteractionController`), as other apps keep the page and Quick Look does not. iOS has no default PDF app: Share PDF.
- A dragged key is `.ownProcess`, for tags only.
- Adding is the alert's one-line field: pasted BibTeX reads the same with line breaks made spaces.
- Row menus show the PDF's first page (`FirstPage`, made only when shown). A swipe left deletes; nothing on the right, where a swipe goes back.
- Spotlight is reindexed after every read (one domain, emptied first). A result opens via `onContinueUserActivity`, in All Entries (`preferredCompactColumn`).
- Deleting removes the folder: iOS has no trash for the user's folders.

## Not verified

Only on the iPad: that it builds (`appCategory: .reference`); the whole UI on iPhone and iPad; synced changes on becoming active; the dark and tinted icons (`appearances` in `Contents.json`); multi-line BibTeX pasted into the alert's field (if cut, adding needs a sheet with a `TextEditor`).
