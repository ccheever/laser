fn main() {
    let abi = std::env::var("AD_ABI").unwrap();
    println!("cargo:rustc-link-search=native={abi}");
    println!("cargo:rustc-link-lib=static=door");
    println!("cargo:rerun-if-changed={abi}/libdoor.a");
}
