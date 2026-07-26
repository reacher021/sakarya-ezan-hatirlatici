fn main() {
    // MinGW/ld exports every symbol from linked rlibs by default, which
    // exceeds the PE/COFF 65535 ordinal limit for this Tauri cdylib.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu")
    {
        println!("cargo::rustc-link-arg=-Wl,--exclude-libs=ALL,--exclude-all-symbols");
    }
    tauri_build::build()
}
