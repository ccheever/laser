fn main() {
    println!("cargo:rerun-if-env-changed=TMPDIR");
    println!(
        "cargo:rustc-link-search=native={}",
        std::env::var("TMPDIR").unwrap()
    );
    println!("cargo:rustc-link-lib=static=win");
    println!("cargo:rerun-if-changed=src/bindings.rs");
}
