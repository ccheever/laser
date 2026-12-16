// Both pinned game profiles check overflow. Explicit Cargo profile
// overrides precede the rustc codegen flags supplied by the caller.
fn game_arithmetic() {
    let profile = if std::env::var("PROFILE").unwrap() == "release" { "RELEASE" } else { "DEV" };
    let var = format!("CARGO_PROFILE_{profile}_OVERFLOW_CHECKS");
    println!("cargo:rerun-if-env-changed={var}");
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    let mut checked = std::env::var(var).unwrap_or_else(|_| "true".to_string());
    let flags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    for flag in flags.split('\x1f') {
        let option = flag.strip_prefix("-C").unwrap_or(flag);
        if let Some(value) = option.strip_prefix("overflow-checks=") {
            checked = value.to_string();
        } else if option == "overflow-checks" {
            checked = "yes".into();
        }
    }
    println!("cargo:rustc-check-cfg=cfg(store_wrapping)");
    if matches!(checked.as_str(), "false" | "no" | "off" | "0") {
        println!("cargo:rustc-cfg=store_wrapping");
    }
}
