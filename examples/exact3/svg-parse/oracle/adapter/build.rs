fn main() {
    let root = std::env::var("D").unwrap();
    println!("cargo:rustc-link-search=native={root}/abi");
    println!("cargo:rustc-link-lib=static=svg");
    println!("cargo:rerun-if-changed={root}/abi/libsvg.a");
}
