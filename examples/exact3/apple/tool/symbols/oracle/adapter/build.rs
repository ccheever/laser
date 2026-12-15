fn main() {
    let dir = std::env::var("SYMBOL_WORK").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=symbols");
    println!("cargo:rerun-if-changed={dir}/libsymbols.a");
}
