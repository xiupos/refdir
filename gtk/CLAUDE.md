# The GNOME app

`refdir-gtk`, on the crate `refdir` (`../refdir`). What the code does not say by itself: the
reasons behind decisions, pitfalls, and how to test the app. `../CLAUDE.md` has what the whole
repository shares, `../refdir/CLAUDE.md` the reasons of the format and the library. Commands here
run from the top of the repository.

## Layout

| Path | Contents |
|---|---|
| `src/main.rs` | The window: places (all, tags), the list, adding, the folder setting, watching the library |
| `src/entry.rs` | `EntryPane`: one entry |
| `src/preview.rs` | Previews by GNOME's previewer, Sushi |
| `src/search.rs` | GNOME Shell's search (`--search-provider`) |
| `data/`, `build.rs`, `meson.build` | Icons, desktop entry, metainfo, the settings schema, D-Bus services, Shell's search provider |

Crates are renamed: `gtk` is gtk4 and `adw` is libadwaita.

## App

- **Components** are relm4's, as its book writes them: `#[relm4::component]` with `view!` and
  `#[watch]`, factories for rows made from data (places, tags, files), `TypedListView` with a
  filter for the list, relm4's actions and `menu!`.
- **Three panes**: two `AdwNavigationSplitView`s, one inside the other's content. Under 860sp
  the inner one collapses, under 560sp both.
- **The places** are one `navigation-sidebar` list: all entries, then the tags with their
  counts (`refdir::by_namespace`): each namespace's under its name, its first letter upper case,
  each by its name there, then the others under "Tags". A heading goes over the first row of
  each group (`set_header_func`, by the row's widget name, `ns:NAMESPACE` or `tag`, ignoring
  ASCII case; `invalidate_headers` after a rebuild).
- **The library is watched** with `GFileMonitor`s on its folder and every folder in it, as a
  program makes an entry's folder before its `entry.bib`. Changes read the library again 200 ms
  after the first (`Msg::Changed`), once for all that come meanwhile: renaming a tag, or a sync,
  writes many files at once. The list is rebuilt only if what was read changed.
- **Menus on rows.** A right click, or a long press with a finger, opens a row's menu
  (`context_menu`, a `PopoverMenu` the row keeps): an entry's Read, Preview, Show in Files, Copy Key,
  Copy BibTeX, Remove from Tag (only in a tag's place: its action is disabled elsewhere, and
  the items hide when theirs is, `hidden-when`), Move to Trash; a tag's Rename and Remove. Their actions are the window's, with
  the key or the tag as their target, so that one menu model serves every row. The entry pane's
  buttons for the same send them to the window too (`RowAction`), which does each in one place.
- **Previews** are Sushi's (`org.gnome.NautilusPreviewer2`), as Files shows them: the space bar
  on the list puts the entry with the focus in the pane, without going to it in a narrow window,
  and shows its PDF, or else its `entry.bib`, over
  the window, and hides it again. The row with the focus is found by its widget's name, the key:
  the list does not tell it, and the row selected is the one hovered (`single-click-activate`).
  The previewer's arrow keys (`SelectionEvent`) put the entry before or after the one shown and
  preview that, the list's focus following, but only while its `ParentHandle` is the handle
  last given: Sushi sends them to every program that listens, Files too. Sushi is told the window's handle (`x11:`, or an
  exported `wayland:` one), so that it shows over it. Without Sushi, the file opens in its app.
- **Opening a file** is GIO's default app for it (`launch_default_for_uri_async`), not
  `gtk::FileLauncher`: that goes through the portal, which starts the app with
  `GIO_USE_VFS=local`, and Papers, without GIO's metadata, forgets the page it was at.
- **Dragging a row** gives its PDF, as a file, to other apps, and its key to a tag of the
  places, which then the entry has (`Msg::Tag`). Both are one `ContentProvider` union, the PDF
  first: an app that takes text gets the PDF's path, or the key when there is no PDF. The tag's
  `DropTarget` takes a `String`, which within the app is the key.
- **Renaming a tag** (`refdir::rename_tag`) writes every entry that has it; a name some have
  already merges the two. The place follows the tag. A dialog opened from a menu focuses its
  field when shown (`connect_map`), as the menu gives focus back while closing.
- **The entry pane**: the main button is Read (the first PDF), else Get PDF (from
  arXiv). The note is saved when it loses focus, and when the pane goes: another entry opened,
  or the app closed. Edit BibTeX opens `entry.bib` in the default app for `text/x-bibtex`;
  the watch shows the edit. An entry that becomes unreadable says why in a toast.
- **Settings** are GSettings (`net.xiupos.Refdir`: `folder`, else `$REFDIR`; `sort`; the
  window's size, bound to its `default-width`, `default-height`, and `maximized`). Meson
  installs the schema; `build.rs` compiles it into the build. `settings()` takes the built one
  first, while it is there: an installed schema may be older, without a key the program reads,
  which GLib makes a crash.
- **The order** (`refdir::sort`) is the setting's own action (`settings.create_action("sort")`,
  as `win.sort`), shown as the choices of the sort menu; a change rebuilds the list.
- **Pango markup.** `adw::ActionRow` titles are markup by default; rows with text from entries
  set `use_markup: false`, since titles contain `<` and `&`.
- **Moving to the trash** asks nothing: the toast's Undo gives the entry back (`untrash`), and
  the trash after it. GIO cannot restore by itself; `untrash` finds in gvfs's `trash:///` the newest item whose
  `trash::orig-path` is the entry's folder and moves it back, as Files does, unless a folder is
  there again.
- **GNOME Shell's search** is `refdir-gtk --search-provider`, a `gio::Application` of its own
  (`net.xiupos.Refdir.SearchProvider`), so that searching never makes the window, which relm4
  makes at startup. It reads the library when a search begins, narrows that, and ends 10 s after
  the last call. A result chosen, and "more", are the app's actions `show-entry` and `search`,
  through `org.freedesktop.Application`: the app is D-Bus activatable (`DBusActivatable`), so
  that D-Bus starts it, as `--gapplication-service`, when it is not running, and an app running
  takes them in its window.
- **Toasts** have high priority, so that a new one replaces the one shown.

## Testing the app

Run it on a virtual X server, so that it never touches the real screen. Needs
`xorg-server-xvfb`, `xdotool`, ImageMagick, and the network.

```bash
Xvfb :99 -screen 0 1400x900x24 -nolisten tcp &
mkdir -p /tmp/rv/config/glib-2.0/settings /tmp/rv/lib
printf "[net/xiupos/Refdir]\nfolder='/tmp/rv/lib'\n" > /tmp/rv/config/glib-2.0/settings/keyfile
dbus-run-session -- env GSETTINGS_BACKEND=keyfile GTK_A11Y=none DISPLAY=:99 WAYLAND_DISPLAY= GDK_BACKEND=x11 GSK_RENDERER=cairo GDK_DEBUG=no-portals XDG_CONFIG_HOME=/tmp/rv/config ./target/debug/refdir-gtk
```

Drive it with `xdotool`, and look with `DISPLAY=:99 import -window root /tmp/rv/shot.png`.

- The app takes a few seconds to show its window: wait for it before the first click.
- `xdotool search --onlyvisible --name .` finds the window for `xdotool windowsize`, which
  shows the narrow layouts.
- `xclip -o -selection clipboard -display :99` shows what Copy BibTeX copied.
- `refdir --library /tmp/rv/lib add …` in another terminal changes the library while the app
  runs, and shows the monitors at work.
- The trash: `/tmp` is tmpfs, which has none. Put the test library under `~/.cache` and give
  the session its own trash: `env XDG_DATA_HOME=~/.cache/rt/data dbus-run-session -- env …`
  (the variable before `dbus-run-session`, so that gvfs's trash has it too). A toast lasts 5
  seconds: click Undo in the same command that moves to the trash.
- The file dialogs are the portal's, and hard to drive here: set the folder in the keyfile.
- GNOME Shell's search, without Shell: put `.service` files naming `target/debug/refdir-gtk`
  (`--gapplication-service`, `--search-provider`) in `$XDG_DATA_HOME/dbus-1/services`, give the
  variables before `dbus-run-session`, as D-Bus starts the programs, and call the provider:
  `gdbus call --session --dest net.xiupos.Refdir.SearchProvider --object-path
  /net/xiupos/Refdir/SearchProvider --method org.gnome.Shell.SearchProvider2.ActivateResult
  KEY "['word']" "uint32 0"` (`GetInitialResultSet "['word']"`, `LaunchSearch`).
- Keys: `xdotool key` without `--window`, to the window with the focus; with `--window`, the
  events are synthetic, which GTK ignores.
- Another `refdir-gtk` may be the user's own: stop only those whose environment has
  `DISPLAY=:99`.

## Not verified

- Exporting and choosing a folder with the file dialogs
- Opening files and links in other apps
