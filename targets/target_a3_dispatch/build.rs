//! Portable C11 build script for Milestone A3 (`LLP 0014 §2`):
//! Compiles `src/dispatch_harness.c` (which includes `generated/dispatch_arith_laser.h`) with
//! Clang `-O3` and archives it into `liblaser_a3.a`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=generated/dispatch_arith_laser.h");
    println!("cargo:rerun-if-changed=generated/dispatch_arith_laser_glue.h");
    println!("cargo:rerun-if-changed=src/dispatch_harness.c");
    println!("cargo:rerun-if-changed=laser/dispatch_arith_laser.lsr");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let obj = out_dir.join("dispatch_harness.o");
    let status = Command::new("clang")
        .args([
            "-std=c11",
            "-O3",
            "-fno-strict-aliasing",
            "-ffp-contract=off",
            "-fno-fast-math",
            "-Wall",
            "-Wextra",
            "-Wno-parentheses-equality",
            "-Wno-unused-function",
            "-Wno-initializer-overrides",
            "-Werror=unknown-attributes",
            "-Igenerated",
            "-c",
            "src/dispatch_harness.c",
            "-o",
        ])
        .arg(&obj)
        .status()
        .expect("spawn clang");
    assert!(status.success(), "clang failed on src/dispatch_harness.c");

    let lib = out_dir.join("liblaser_a3.a");
    let _ = std::fs::remove_file(&lib);
    let st = Command::new("ar")
        .args(["rcsD"])
        .arg(&lib)
        .arg(&obj)
        .status()
        .expect("spawn ar");
    assert!(st.success(), "ar rcsD failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=laser_a3");
    println!("cargo:rustc-link-lib=m");
}
