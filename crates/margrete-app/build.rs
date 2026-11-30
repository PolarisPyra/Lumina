//! Embeds the Windows resources (the application icon) into `margrete.exe`.

// Rust guideline compliant 2026-10-09

fn main() {
    println!("cargo:rerun-if-changed=assets/margrete.rc");
    println!("cargo:rerun-if-changed=assets/icon/margrete.ico");
    // The target, not the host: cross-compiling from Linux embeds the icon with MinGW's windres.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/margrete.rc", embed_resource::NONE)
            .manifest_required()
            .expect("the Windows icon resource compiles");
    }
}
