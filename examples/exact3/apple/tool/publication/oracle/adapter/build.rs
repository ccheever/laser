fn main() {
    let path = std::env::var("PUBLICATION_WORK").unwrap();
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=publication");
    println!("cargo:rerun-if-changed={path}/libpublication.a");
    println!("cargo:rerun-if-changed={path}/abi/publication.rs");
}
