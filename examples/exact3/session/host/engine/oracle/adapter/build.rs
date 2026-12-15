fn main() {
    let dir = std::env::var("K_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=port");
    println!("cargo:rerun-if-changed={dir}/libport.a");
}
