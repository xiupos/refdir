//! GNOME Shell's search: a service of its own, so that searching never makes the window. A result
//! is a key; choosing it, or "more", runs the app's action `show-entry` or `search`

use gtk::{gio, glib, prelude::*};
use refdir::{Entry, Library};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

const BUS: &str = "net.xiupos.Refdir.SearchProvider";
const PATH: &str = "/net/xiupos/Refdir/SearchProvider";
const INTERFACE: &str = r#"<node><interface name="org.gnome.Shell.SearchProvider2">
<method name="GetInitialResultSet"><arg type="as" direction="in"/><arg type="as" direction="out"/></method>
<method name="GetSubsearchResultSet"><arg type="as" direction="in"/><arg type="as" direction="in"/><arg type="as" direction="out"/></method>
<method name="GetResultMetas"><arg type="as" direction="in"/><arg type="aa{sv}" direction="out"/></method>
<method name="ActivateResult"><arg type="s" direction="in"/><arg type="as" direction="in"/><arg type="u" direction="in"/></method>
<method name="LaunchSearch"><arg type="as" direction="in"/><arg type="u" direction="in"/></method>
</interface></node>"#;

pub fn run() -> glib::ExitCode {
    let connection =
        gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).expect("the session bus");
    let main = glib::MainLoop::new(None, false);
    // Long: a start is slow
    let wait = {
        let main = main.clone();
        move || {
            let main = main.clone();
            glib::timeout_add_seconds_local_once(600, move || main.quit())
        }
    };
    let timer = Cell::new(Some(wait()));
    // The library as read when a search begins: narrowing it searches the same
    let library = RefCell::new(Library::default());
    let call = move |connection: gio::DBusConnection,
                     _: Option<&str>,
                     _: &str,
                     _: Option<&str>,
                     method: &str,
                     params: glib::Variant,
                     invocation: gio::DBusMethodInvocation| {
        if let Some(t) = timer.take() {
            t.remove();
        }
        timer.set(Some(wait()));
        let strings = |i: usize| params.child_value(i).get::<Vec<String>>().unwrap_or_default();
        // Read again when a search begins, or when it began before the service last ended
        if method == "GetInitialResultSet" || library.borrow().entries.is_empty() {
            *library.borrow_mut() = read();
        }
        let reply = match method {
            "GetInitialResultSet" => Some(found(&library.borrow(), &strings(0)).to_variant()),
            // Not among the previous results: Shell gives none for a reply that came after the next key,
            // and longer terms only narrow
            "GetSubsearchResultSet" => Some(found(&library.borrow(), &strings(1)).to_variant()),
            "GetResultMetas" => Some(metas(&library.borrow(), &strings(0)).to_variant()),
            "ActivateResult" => {
                app_action(
                    &connection,
                    "show-entry",
                    &params.child_value(0).get::<String>().unwrap_or_default(),
                );
                None
            }
            _ => {
                app_action(&connection, "search", &strings(0).join(" "));
                None
            }
        };
        invocation.return_value(reply.map(|r| glib::Variant::tuple_from_iter([r])).as_ref());
    };
    let info =
        gio::DBusNodeInfo::for_xml(INTERFACE).unwrap().lookup_interface("org.gnome.Shell.SearchProvider2");
    connection.register_object(PATH, &info.unwrap()).method_call(call).build().expect("the search's object");
    // The name after the object: the call that started the service comes once the name is owned, which
    // `gio::Application` does before `startup`. Not `bus_own_name`: gio-rs panics when the bus closes
    let owner = connection.call_sync(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "RequestName",
        Some(&(BUS, 4u32).to_variant()), // DO_NOT_QUEUE
        None,
        gio::DBusCallFlags::NONE,
        -1,
        gio::Cancellable::NONE,
    );
    if owner.ok().and_then(|r| r.get::<(u32,)>()) != Some((1,)) {
        return glib::ExitCode::FAILURE;
    }
    main.run();
    glib::ExitCode::SUCCESS
}

fn app_action(connection: &gio::DBusConnection, action: &str, text: &str) {
    let params = (action, vec![text.to_variant()], HashMap::<String, glib::Variant>::new()).to_variant();
    let (bus, path, interface) = (super::APP_ID, "/net/xiupos/Refdir", "org.freedesktop.Application");
    let none = gio::Cancellable::NONE;
    connection.call(
        Some(bus),
        path,
        interface,
        "ActivateAction",
        Some(&params),
        None,
        gio::DBusCallFlags::NONE,
        -1,
        none,
        |r| {
            if let Err(e) = r {
                eprintln!("refdir-gtk: cannot reach the app: {e}");
            }
        },
    );
}

/// Empty if there is no folder or it cannot be read
fn read() -> Library {
    super::folder(&super::settings()).and_then(|f| Library::read(&f).ok()).unwrap_or_default()
}

fn found(library: &Library, terms: &[String]) -> Vec<String> {
    let search = terms.join(" ");
    library.entries.iter().filter(|e| e.matches(&search)).map(|e| e.key().to_owned()).collect()
}

fn metas(library: &Library, keys: &[String]) -> Vec<HashMap<String, glib::Variant>> {
    let meta = |e: &Entry| {
        let name = Some(e.title()).filter(|t| !t.is_empty()).unwrap_or(e.key().to_owned());
        let about: Vec<String> =
            [e.byline()].into_iter().chain(e.year()).chain([e.key().to_owned()]).collect();
        HashMap::from([
            ("id".to_owned(), e.key().to_variant()),
            ("name".to_owned(), name.to_variant()),
            (
                "description".to_owned(),
                about.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ").to_variant(),
            ),
        ])
    };
    keys.iter().filter_map(|k| library.find(k)).map(meta).collect()
}
