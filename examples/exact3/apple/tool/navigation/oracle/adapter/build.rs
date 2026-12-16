fn main() {
    let root = std::env::var("NAV_LIB").unwrap();
    println!("cargo:rerun-if-env-changed=NAV_LIB");
    println!("cargo:rerun-if-changed={root}/liblinked.a");
    println!("cargo:rustc-link-search=native={root}");
    println!("cargo:rustc-link-lib=static=linked");
}
