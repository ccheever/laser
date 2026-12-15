fn main() {
    let path = std::env::var("KH_DIR").unwrap();
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rerun-if-changed={path}/libkh.a");
    println!("cargo:rerun-if-changed={path}/abi/kh.rs");
    std::fs::copy(
        format!("{path}/abi/kh.rs"),
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("kh.rs"),
    )
    .unwrap();
}
