fn main() {
    let dir = std::path::Path::new(env!("ACTIVE_DIR"));
    println!("cargo:rustc-link-search={}", dir.display());
    for file in ["libactive_bindings.rlib", "active_build"] {
        println!("cargo:rerun-if-changed={}", dir.join(file).display());
    }
    assert!(std::process::Command::new(dir.join("active_build"))
        .arg("1")
        .env("ACTIVE_BUILD_TRACE", dir.join("cargo.trace"))
        .status()
        .unwrap()
        .success());
}
