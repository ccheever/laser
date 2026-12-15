fn main() {
    let dir = std::env::var("EC_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=EC_DIR");
    println!("cargo:rerun-if-changed={dir}/libec.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=ec");
}
