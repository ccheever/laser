fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("TMPDIR").unwrap());
    println!("cargo:rustc-link-lib=static=web");
    println!("cargo:rerun-if-changed={}/libweb.a",std::env::var("TMPDIR").unwrap());
}
