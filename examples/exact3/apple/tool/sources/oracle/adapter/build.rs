fn main() {
    let path = std::env::var("AT_SOURCES_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=AT_SOURCES_DIR");
    println!("cargo:rerun-if-changed={path}/libsources.a");
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=sources");
}
