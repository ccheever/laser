// @ref LLP 0002.003#115-for-ccheever — prototypes never enter the literal/receipt build
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let source =
        PathBuf::from(env::var_os("EXPERIMENT_ASM").expect("set EXPERIMENT_ASM explicitly"))
            .canonicalize()
            .expect("experimental assembly");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let object = out.join("experiment.o");
    let status = Command::new("clang")
        .args(["-c", "-g"])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .status()
        .unwrap();
    assert!(status.success(), "assemble experiment");
    let symbols = Command::new("nm").arg("-n").arg(&object).output().unwrap();
    assert!(symbols.status.success());
    let symbols = String::from_utf8(symbols.stdout).unwrap();
    let address = |name: &str| -> usize {
        let line = symbols
            .lines()
            .find(|line| line.split_whitespace().last() == Some(name))
            .unwrap();
        usize::from_str_radix(line.split_whitespace().next().unwrap(), 16).unwrap()
    };
    let extent = address("_experiment_image_end") - address("_experiment_image");
    // @ref LLP 0002.003#118-s4-the-route — inlining changes the separate experimental frame layout.
    let frames: usize = env::var("EXPERIMENT_FRAME_BYTES")
        .unwrap_or_else(|_| "25904".into())
        .parse()
        .expect("private frame extent");
    fs::write(out.join("image.rs"), format!("const EXPERIMENT_FRAME_BYTES: usize = {frames};\nextern \"C\" {{ static experiment_image: [u8; {extent}]; static experiment_image_end: u8; }}")).unwrap();
    println!("cargo:rustc-link-arg={}", object.display());
    let profiler = out.join("profiler.o");
    assert!(Command::new("clang")
        .args(["-O2", "-c", "profiler.c", "-o"])
        .arg(&profiler)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", profiler.display());
    println!("cargo:rerun-if-changed=profiler.c");
    println!("cargo:rerun-if-env-changed=EXPERIMENT_ASM");
    println!("cargo:rerun-if-env-changed=EXPERIMENT_FRAME_BYTES");
    println!("cargo:rerun-if-changed={}", source.display());
}
