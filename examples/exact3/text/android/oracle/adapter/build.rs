fn main() {
    println!("cargo:rustc-check-cfg=cfg(ta_small_pages)");
    println!("cargo:rerun-if-env-changed=TA_ABI");
    let dir = std::env::var("TA_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    for lib in ["android", "owned", "jni_owner"] {
        println!("cargo:rerun-if-changed={dir}/lib{lib}.a");
        println!("cargo:rustc-link-lib=static={lib}");
    }
}
