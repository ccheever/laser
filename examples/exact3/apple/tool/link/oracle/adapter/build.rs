fn main() {
    let root = std::env::var("LINK_LIB").unwrap();
    println!("cargo:rerun-if-env-changed=LINK_LIB");
    println!("cargo:rerun-if-changed={root}/liblink.a");
    println!("cargo:rerun-if-changed={root}/abi/link.rs");
    println!("cargo:rustc-link-search=native={root}");
    println!("cargo:rustc-link-lib=static=link");
}
