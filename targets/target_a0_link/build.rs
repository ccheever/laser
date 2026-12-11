//! Portable C11 build script for Milestone A0 (`LLP 0014 §1.3, §2`).
//! Compiles the committed generated `a0_kernel.c` with clang + ar (zero external crates!).

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=generated/a0_kernel.c");
    println!("cargo:rerun-if-changed=generated/a0_kernel.h");
    println!("cargo:rerun-if-changed=generated/a0_kernel.rs");
    println!("cargo:rerun-if-changed=a0_kernel.lsr");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let obj = out_dir.join("a0_kernel.o");
    let lib = out_dir.join("liblaser_a0.a");

    let status = Command::new("clang")
        .args([
            "-std=c11",
            "-O3",
            "-fno-strict-aliasing",
            "-ffp-contract=off",
            "-fno-fast-math",
            "-Wall",
            "-Wextra",
            "-Werror=unknown-attributes",
            "-c",
            "generated/a0_kernel.c",
            "-o",
        ])
        .arg(&obj)
        .status()
        .expect("spawn clang");
    assert!(status.success(), "clang failed to compile generated/a0_kernel.c");

    let _ = std::fs::remove_file(&lib);
    let ar = Command::new("ar")
        .args(["rcsD"])
        .arg(&lib)
        .arg(&obj)
        .status()
        .expect("spawn ar");
    assert!(ar.success(), "ar rcsD failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=laser_a0");
}
