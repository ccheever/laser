//! Portable C11 + Two-TU AVX2 build script for Target D (`LLP 0033`):
//! Compiles Lean-certified `levenshtein_wf.c` + `levenshtein_myers.c` (baseline SSE2/NEON/scalar
//! AND x86-64 `-mavx2` second TU) with zero external crates!

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn compile_c(src: &str, out: &PathBuf, extra_flags: &[&str]) {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-std=c11",
        "-O3",
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Wno-unused-function",
        "-Werror=unknown-attributes",
        "-Igenerated",
    ]);
    cmd.args(extra_flags);
    cmd.args(["-c", src, "-o"]).arg(out);
    let st = cmd.status().expect("spawn clang");
    assert!(st.success(), "clang failed compiling {src} with {extra_flags:?}");
}

fn main() {
    for f in [
        "generated/laser_rt.h",
        "generated/levenshtein_wf.c",
        "generated/levenshtein_wf.h",
        "generated/levenshtein_wf.rs",
        "generated/levenshtein_myers.c",
        "generated/levenshtein_myers.h",
        "generated/levenshtein_myers.rs",
        "generated/avx2/levenshtein_myers.c",
        "laser/levenshtein_wf.lsr",
        "laser/levenshtein_myers.lsr",
    ] {
        println!("cargo:rerun-if-changed={f}");
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let obj_wf = out_dir.join("levenshtein_wf.o");
    let obj_myers = out_dir.join("levenshtein_myers.o");
    let lib = out_dir.join("liblaser_target_d.a");

    compile_c("generated/levenshtein_wf.c", &obj_wf, &[]);
    compile_c("generated/levenshtein_myers.c", &obj_myers, &[]);

    let mut objs = vec![obj_wf, obj_myers];

    #[cfg(target_arch = "x86_64")]
    {
        let obj_wf_avx2 = out_dir.join("levenshtein_wf_avx2.o");
        let obj_myers_avx2 = out_dir.join("levenshtein_myers_avx2.o");
        compile_c("generated/avx2/levenshtein_wf.c", &obj_wf_avx2, &["-mavx2"]);
        compile_c("generated/avx2/levenshtein_myers.c", &obj_myers_avx2, &["-mavx2"]);
        objs.push(obj_wf_avx2);
        objs.push(obj_myers_avx2);
    }

    let _ = std::fs::remove_file(&lib);
    let mut ar = Command::new("ar");
    ar.arg("rcsD").arg(&lib);
    for o in &objs {
        ar.arg(o);
    }
    let st = ar.status().expect("spawn ar");
    assert!(st.success(), "ar rcsD failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=laser_target_d");
}
