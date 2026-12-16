fn main() {
    let work = std::env::var("PUBLICATION_WORK").unwrap();
    println!("cargo:rustc-link-search=native={work}/joined");
    println!("cargo:rustc-link-lib=static=at");
    println!("cargo:rerun-if-changed={work}/joined/libat.a");
    println!("cargo:rerun-if-changed={work}/joined/abi/apple_join.rs");
}
