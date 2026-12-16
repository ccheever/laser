fn main() {
    println!("cargo:rerun-if-changed=src/tags.rs");
    let dir = std::env::var("OUT_DIR").unwrap();
    let bindings = std::env::var("CL_VOCAB_BINDINGS").unwrap();
    let lib = std::env::var("CL_VOCAB_DIR").unwrap();
    println!("cargo:rerun-if-changed={bindings}");
    println!("cargo:rerun-if-changed={lib}/vocab.rs");
    println!("cargo:rerun-if-changed={lib}/libvocabulary.a");
    assert!(
        std::process::Command::new(std::env::var_os("RUSTC").unwrap())
            .args([
                "--edition=2021",
                "--crate-type=rlib",
                "--crate-name=cl_ffi",
                "--out-dir",
                &dir,
                &bindings
            ])
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-search=all={dir}");
    println!("cargo:rustc-link-search=native={lib}");
    println!("cargo:rustc-link-lib=static=vocabulary");
    std::fs::copy(format!("{lib}/vocab.rs"), format!("{dir}/vocab.rs")).unwrap();
}
