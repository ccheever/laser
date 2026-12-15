fn main() {
    println!(
        "cargo:rustc-link-search=native={}",
        std::env::var("TMPDIR").unwrap()
    );
    println!("cargo:rustc-link-lib=static=svg");
    println!("cargo:rerun-if-changed=src/bindings.rs");
}
