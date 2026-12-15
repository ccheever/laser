fn main() {
    let dir = std::env::var("MAC_K_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=MAC_K_DIR");
    println!("cargo:rerun-if-changed={dir}/libmac.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=mac");
}
