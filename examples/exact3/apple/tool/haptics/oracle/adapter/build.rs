fn main() {
    let w = std::env::var("AH_WORK").unwrap();
    println!("cargo:rerun-if-env-changed=AH_WORK");
    println!("cargo:rustc-link-search=native={w}");
    println!("cargo:rustc-link-lib=static=haptic");
    println!("cargo:rerun-if-changed={w}/libhaptic.a");
}
