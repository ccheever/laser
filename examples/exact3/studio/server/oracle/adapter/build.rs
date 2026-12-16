fn main() {
    let path = std::env::var("K_ABI").unwrap();
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=server");
    println!("cargo:rerun-if-changed={path}/libserver.a");
}
