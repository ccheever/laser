fn main() {
    println!("cargo:rerun-if-env-changed=INTL_WORK");
    let dir = std::env::var("INTL_WORK").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    for name in ["format_k"] {
        println!("cargo:rerun-if-changed={dir}/lib{name}.a");
        println!("cargo:rustc-link-lib=static={name}");
    }
}
