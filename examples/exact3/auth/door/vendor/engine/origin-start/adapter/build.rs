fn main() {
    println!("cargo:rerun-if-env-changed=OST_LIB");
    let dir = std::env::var("OST_LIB").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=ost");
    println!("cargo:rerun-if-changed={dir}/libost.a");
}
