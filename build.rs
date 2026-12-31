fn main() {
    println!("cargo:rerun-if-changed=assets/hator-studio.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Keep the optional LLVM-MinGW cross-build self-contained as well.
        if std::env::var("TARGET").is_ok_and(|t| t.ends_with("windows-gnullvm")) {
            println!("cargo:rustc-link-lib=static=unwind");
        }
        tauri_winres::WindowsResource::new()
            .set_icon("assets/hator-studio.ico")
            .set("FileDescription", "Hator Studio")
            .set("ProductName", "Hator Studio")
            .set("CompanyName", "CBoYXD")
            .set("LegalCopyright", "Copyright 2026 CBoYXD")
            .compile()
            .expect("Could not embed the application icon and version");
    }
}
