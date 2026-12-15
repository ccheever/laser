fn main() {
    let dir=std::env::var("EO_OUT").unwrap();
    println!("cargo:rustc-link-search={dir}");
    println!("cargo:rerun-if-changed={dir}/libeo_k.rlib");
}
