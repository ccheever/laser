fn main() {
    println!("cargo:rerun-if-env-changed=BACKGROUND_ABI");
    let path = std::env::var("BACKGROUND_ABI").unwrap();
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=bg");
    println!("cargo:rerun-if-changed={path}/libbg.a");
}
