fn main() {
    let root = std::env::var("PRODUCTS_LIB").unwrap();
    println!("cargo:rerun-if-env-changed=PRODUCTS_LIB");
    println!("cargo:rerun-if-changed={root}/libproducts.a");
    println!("cargo:rustc-link-search=native={root}");
    println!("cargo:rustc-link-lib=static=products");
}
