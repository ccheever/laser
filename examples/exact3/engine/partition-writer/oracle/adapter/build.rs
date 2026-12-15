fn main() {
    let dir = std::env::var("PW_BUILD").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=pw");
    println!("cargo:rerun-if-changed={dir}/libpw.a");
    println!("cargo:rerun-if-env-changed=PW_BUILD");
}
