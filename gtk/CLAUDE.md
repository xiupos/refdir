# GNOME app

`refdir-gtk`, on the crate `refdir`. Shared: `../CLAUDE.md`; the library's reasons: `../refdir/CLAUDE.md`. Commands run from the top.

- `gtk` is gtk4 and `adw` libadwaita.
- Components as relm4's book writes them: `#[relm4::component]`, `view!`, `#[watch]`, factories for rows from data, `TypedListView` with a filter, relm4's actions and `menu!`.
- Row menus' actions are the window's, with the key or tag as target, so one menu model serves every row; the entry pane's buttons send the same (`RowAction`).

## Reasons and pitfalls

- **Watching.** A `GFileMonitor` on the folder and every entry folder, since a program makes the folder before `entry.bib`. Changes reread 200 ms after the first, once for all: a rename or a sync writes many files. The list is rebuilt only if something changed.
- **Place headings** use `set_header_func` by the row's widget name (`ns:NAMESPACE` or `tag`); call `invalidate_headers` after a rebuild.
- **Previews** are Sushi's (`org.gnome.NautilusPreviewer2`). The focused row is found by its widget name, the key: the list does not tell it, and the selected row is the hovered one (`single-click-activate`). Sushi's arrow keys (`SelectionEvent`) go to every listener, Files too: follow them only while `ParentHandle` is the last one given. Give Sushi the window's handle (`x11:` or exported `wayland:`).
- **Opening files** uses `launch_default_for_uri_async`, not `gtk::FileLauncher`: the portal starts the app with `GIO_USE_VFS=local`, and Papers forgets its page.
- **Dragging a row**: one `ContentProvider` union, the PDF first; the tag's `DropTarget` takes a `String`, the key.
- A dialog opened from a menu focuses its field in `connect_map`: the closing menu gives the focus back.
- **Settings**: GSettings `net.xiupos.Refdir`. `settings()` prefers the schema `build.rs` compiled: an older installed one lacks keys, which crashes GLib. Sort is `settings.create_action("sort")`.
- Rows with entry text set `use_markup: false`: titles hold `<` and `&`.
- **Trash** asks nothing; Undo calls `untrash`, which finds the newest item in `trash:///` whose `trash::orig-path` is the folder, unless one is there again.
- **Shell search** is `refdir-gtk --search-provider`, its own `gio::Application`, so searching never makes the window (relm4 makes it at startup). It ends 10 s after the last call. Results go to the app's `show-entry` and `search` actions; the app is `DBusActivatable`.
- Toasts have high priority, so a new one replaces the one shown.

## Testing the app

On Xvfb. Needs `xorg-server-xvfb`, `xdotool`, ImageMagick, the network.

```sh
Xvfb :99 -screen 0 1400x900x24 -nolisten tcp &
mkdir -p /tmp/rv/config/glib-2.0/settings /tmp/rv/lib
printf "[net/xiupos/Refdir]\nfolder='/tmp/rv/lib'\n" > /tmp/rv/config/glib-2.0/settings/keyfile
dbus-run-session -- env GSETTINGS_BACKEND=keyfile GTK_A11Y=none DISPLAY=:99 WAYLAND_DISPLAY= GDK_BACKEND=x11 GSK_RENDERER=cairo GDK_DEBUG=no-portals XDG_CONFIG_HOME=/tmp/rv/config ./target/debug/refdir-gtk
```

Look with `DISPLAY=:99 import -window root /tmp/rv/shot.png`.

- Wait a few seconds for the window before the first click.
- `xdotool key` without `--window`: GTK ignores synthetic events.
- `xdotool search --onlyvisible --name .` then `windowsize` shows narrow layouts.
- `xclip -o -selection clipboard -display :99` shows what was copied.
- `refdir --library /tmp/rv/lib add …` meanwhile shows the monitors.
- Trash: `/tmp` has none. Use a library under `~/.cache` and `env XDG_DATA_HOME=~/.cache/rt/data dbus-run-session -- env …` (before `dbus-run-session`, for gvfs). Click Undo in the same command: a toast lasts 5 s.
- File dialogs are the portal's: set the folder in the keyfile.
- Shell search: `.service` files for `target/debug/refdir-gtk` (`--gapplication-service`, `--search-provider`) in `$XDG_DATA_HOME/dbus-1/services`, variables before `dbus-run-session`, then `gdbus call --session --dest net.xiupos.Refdir.SearchProvider --object-path /net/xiupos/Refdir/SearchProvider --method org.gnome.Shell.SearchProvider2.ActivateResult KEY "['word']" "uint32 0"`.
- Stop only the `refdir-gtk` whose environment has `DISPLAY=:99`.

Not verified: the file dialogs (export, choosing a folder), opening files and links in other apps.
