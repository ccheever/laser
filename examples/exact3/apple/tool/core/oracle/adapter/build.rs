fn main() {
    let path = std::env::var("CORE_WORK").unwrap();
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=coreport");
    println!("cargo:rerun-if-env-changed=CORE_WORK");
    println!("cargo:rerun-if-changed={path}/libcoreport.a");
    println!("cargo:rerun-if-changed={path}/abi/core.rs");
}
