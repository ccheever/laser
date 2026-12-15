fn main() {
    let work = std::env::var("AT_WORK").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=packages");
    println!("cargo:rerun-if-changed={work}/libpackages.a");
}
