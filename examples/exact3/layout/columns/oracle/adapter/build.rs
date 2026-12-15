fn main() {
    println!("cargo:rerun-if-env-changed=COLUMNS_LIB");
    println!("cargo:rerun-if-env-changed=COLUMNS_BINDINGS");
    let dir = std::env::var("COLUMNS_LIB").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=columns");
    println!("cargo:rerun-if-changed={dir}/libcolumns.a");
}
