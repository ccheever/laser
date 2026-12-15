fn main() {
    let w=std::env::var("W").unwrap();
    println!("cargo:rustc-link-search=native={w}");
    println!("cargo:rustc-link-lib=static=catalogue");
    println!("cargo:rerun-if-changed={w}/libcatalogue.a");
    println!("cargo:rerun-if-changed={w}/abi/catalogue.rs");
}
