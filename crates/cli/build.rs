//! Icône et version de l'exécutable Windows. — Icon and version of the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=../gui/assets");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("../gui/assets/atlas-pc-monitor.ico")
        .set("CompanyName", "Bulls64")
        .set("ProductName", "Atlas PC Monitor")
        .set("FileDescription", "Atlas PC Monitor (terminal)")
        .set("InternalName", "AtlasPCMonitor-CLI")
        .set("OriginalFilename", "AtlasPCMonitor-CLI.exe")
        .set("LegalCopyright", "© 2026 Bulls64 — MIT License");
    resource.compile().expect("ressources Windows — Windows resources");
}
