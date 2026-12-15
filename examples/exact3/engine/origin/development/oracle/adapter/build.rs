fn main() {
    let dir = std::env::var("EOD_ABI").unwrap();
    println!("cargo:rerun-if-env-changed=EOD_ABI");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=eod");
    println!("cargo:rerun-if-changed={dir}/libeod.a");
    println!("cargo:rerun-if-changed={dir}/development.rs");
}
