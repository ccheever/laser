fn main() {
    let path = std::env::var("WEB_LINK_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=WEB_LINK_DIR");
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=web");
    println!("cargo:rerun-if-changed={path}/libweb.a");
}
