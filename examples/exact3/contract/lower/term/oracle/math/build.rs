fn main() {
    let root = std::env::var("K_WORK").unwrap();
    println!("cargo:rerun-if-env-changed=K_WORK");
    println!("cargo:rerun-if-changed={root}/libterm.a");
    println!("cargo:rustc-link-search=native={root}");
    println!("cargo:rustc-link-lib=static=term");
}
