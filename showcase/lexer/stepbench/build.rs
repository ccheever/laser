// @ref LLP 0002.003#34-producers — assemble the original twins; embed independent Lean words
use std::{env, fs, path::Path, process::Command};

fn run(command: &mut Command) {
    assert!(command.status().expect("launch build tool").success());
}

fn words(path: &Path) -> Vec<u32> {
    let text = fs::read_to_string(path).unwrap();
    let literal = text.split("def words :").nth(1).unwrap();
    let literal = literal.split("def intended :").next().unwrap();
    literal
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("0x"))
        .map(|line| u32::from_str_radix(&line[2..10], 16).unwrap())
        .collect()
}

fn main() {
    assert_eq!(env::var("CARGO_CFG_TARGET_ARCH").unwrap(), "aarch64");
    assert_eq!(env::var("CARGO_CFG_TARGET_OS").unwrap(), "macos");
    let root = Path::new("../../..").canonicalize().unwrap();
    let out = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let sources = [
        root.join("validator/lower/ident_step.s"),
        root.join("validator/lower/ident_step2.s"),
        Path::new("boundary.s").canonicalize().unwrap(),
    ];
    let mut objects = Vec::new();
    for (i, source) in sources.iter().enumerate() {
        println!("cargo:rerun-if-changed={}", source.display());
        let object = out.join(format!("step{i}.o"));
        run(Command::new("clang")
            .args(["-c", "-target", "arm64-apple-macos"])
            .arg(source)
            .arg("-o")
            .arg(&object));
        objects.push(object);
    }
    let mut generated = String::new();
    for (i, name) in ["IdentImage.lean", "Variant/StepImage.lean"]
        .iter()
        .enumerate()
    {
        let path = root.join("validator/Validator/Lower").join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let words = words(&path);
        assert_eq!(words.len(), [84, 159][i]);
        generated.push_str(&format!(
            "pub const WORDS_{}: &[u32] = &{:?};\n",
            i + 1,
            words
        ));
    }
    fs::write(out.join("expected.rs"), generated).unwrap();
    let archive = out.join("libstep_images.a");
    run(Command::new("ar").arg("crs").arg(archive).args(objects));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=step_images");
    // Cargo hands build scripts the flags as CARGO_ENCODED_RUSTFLAGS, not RUSTFLAGS.
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    println!(
        "cargo:rustc-env=STEPBENCH_RUSTFLAGS={}",
        env::var("CARGO_ENCODED_RUSTFLAGS")
            .unwrap_or_default()
            .replace('\x1f', " ")
    );
    let rustc = Command::new("rustc").arg("--version").output().unwrap();
    println!(
        "cargo:rustc-env=STEPBENCH_RUSTC={}",
        String::from_utf8(rustc.stdout).unwrap().trim()
    );
}
