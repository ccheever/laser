fn main() {
    let root = std::env::var("FIELDS_LIB").unwrap();
    println!("cargo:rerun-if-env-changed=FIELDS_LIB");
    println!("cargo:rerun-if-changed={root}/libfields.a");
    println!("cargo:rustc-link-search=native={root}");
    println!("cargo:rustc-link-lib=static=fields");
}
