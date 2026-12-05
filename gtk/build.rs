//! Compiles the settings schema next to the build, where a debug build looks first; else it uses Meson's

fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    println!("cargo:rustc-env=SCHEMA_DIR={out}");
    println!("cargo:rerun-if-changed=data/net.xiupos.Refdir.gschema.xml");
    let status = std::process::Command::new("glib-compile-schemas")
        .args(["--strict", "--targetdir", &out, "data"])
        .status()
        .expect("glib-compile-schemas, from GLib, is needed to build the app");
    assert!(status.success(), "the settings schema does not compile");
}
