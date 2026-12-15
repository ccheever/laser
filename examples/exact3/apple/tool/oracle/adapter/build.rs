fn main() {
    let work = std::env::var("AT_WORK").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=at");
    println!("cargo:rerun-if-changed={work}/libat.a");
}
