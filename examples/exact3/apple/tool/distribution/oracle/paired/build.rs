fn main() {
    println!("cargo:rerun-if-env-changed=DIST_LIB");
    let dir = std::env::var("DIST_LIB").unwrap();
    println!("cargo:rerun-if-changed={dir}/libdistribution.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=distribution");
}
