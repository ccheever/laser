fn main() {
    let dir = std::env::var("LABI_LIBS").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    for name in ["logic", "state"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed={dir}/lib{name}.a");
    }
}
