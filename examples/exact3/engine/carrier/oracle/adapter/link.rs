fn main() {
    let dir = std::env::var("K_ABI").unwrap();
    let name = env!("CARGO_PKG_NAME").split('-').next_back().unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=k{name}");
    println!("cargo:rerun-if-changed={dir}/libk{name}.a");
}
