//! Portable C11 build script for Milestone A1 (`LLP 0014 §1.3, §2`):
//! Compiles all 3 generated C11 modules (`ascii_simd.c`, `ibsl_v1.c`, `seam_tokens.c`) with
//! Clang `-O3` and archives them into `liblaser_a1.a` (zero external build-dep crates!).

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let mods = ["std.utf8", "ascii_simd", "ibsl_v1", "seam_tokens"];
    println!("cargo:rerun-if-changed=../../std/utf8.lsr");
    println!("cargo:rerun-if-changed=generated/laser_rt.h");
    for m in mods {
        println!("cargo:rerun-if-changed=generated/{m}.c");
        println!("cargo:rerun-if-changed=generated/{m}.h");
        println!("cargo:rerun-if-changed=generated/{m}.rs");
        if !m.starts_with("std.") {
            println!("cargo:rerun-if-changed=laser/{m}.lsr");
        }
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let mut objs = Vec::new();
    for m in mods {
        let obj = out_dir.join(format!("{m}.o"));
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
                "-Werror=unknown-attributes",
                "-c",
                &format!("generated/{m}.c"),
                "-o",
            ])
            .arg(&obj)
            .status()
            .expect("spawn clang");
        assert!(status.success(), "clang failed on generated/{m}.c");
        objs.push(obj);
    }

    let lib = out_dir.join("liblaser_a1.a");
    let _ = std::fs::remove_file(&lib);
    let mut ar = Command::new("ar");
    ar.arg("rcsD").arg(&lib);
    for o in &objs {
        ar.arg(o);
    }
    let st = ar.status().expect("spawn ar");
    assert!(st.success(), "ar rcsD failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=laser_a1");
}
