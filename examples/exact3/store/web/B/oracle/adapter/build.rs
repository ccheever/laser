fn main() {
    println!("cargo:rustc-link-search=native={}", env!("ROW_LIB"));
    println!("cargo:rustc-link-lib=static=rows");
    println!("cargo:rerun-if-changed={}/librows.a", env!("ROW_LIB"));
    println!("cargo:rerun-if-changed=src");
}
