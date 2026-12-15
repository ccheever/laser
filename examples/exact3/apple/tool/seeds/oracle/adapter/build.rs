fn main() {
    let work = std::env::var("SEEDS_WORK").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=seeds");
    println!("cargo:rerun-if-changed={work}/libseeds.a");
    println!("cargo:rerun-if-changed={work}/abi/seeds.rs");
}
