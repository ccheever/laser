fn main() {
    let dir = std::env::var("WINDOWS_WORK").unwrap();
    println!("cargo:rerun-if-env-changed=WINDOWS_WORK");
    println!("cargo:rerun-if-changed={dir}/libwindows.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=windows");
}
