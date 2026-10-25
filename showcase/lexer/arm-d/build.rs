// @ref LLP 0002.003#36-benchmark-discipline — link one unmodified image into the common harness
#![allow(dead_code)]
#[path = "src/digest.rs"]
mod digest;
#[path = "src/json.rs"]
mod json;
#[path = "src/manifest.rs"]
mod manifest;
#[path = "src/writer.rs"]
mod writer;
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    assert_eq!(
        env::var("CARGO_CFG_TARGET_OS").unwrap(),
        "macos",
        "arm-d requires macOS"
    );
    assert_eq!(
        env::var("CARGO_CFG_TARGET_ARCH").unwrap(),
        "aarch64",
        "arm-d requires ARM64"
    );
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let image = env::var_os("ARM_D_IMAGE");
    let words = env::var_os("ARM_D_WORDS");
    assert_eq!(
        image.is_some(),
        words.is_some(),
        "set both ARM_D_IMAGE and ARM_D_WORDS"
    );
    let force_standin = env::var_os("ARM_D_STANDIN").is_some();
    assert!(
        !force_standin || image.is_none(),
        "ARM_D_STANDIN conflicts with explicit exports"
    );
    let (image, words, standin) = if let (Some(image), Some(words)) = (image, words) {
        (PathBuf::from(image), PathBuf::from(words), false)
    } else if force_standin {
        (
            here.join("image/standin/lexer-image.json"),
            here.join("image/standin/lexer-image.words"),
            true,
        )
    } else {
        // @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — a missing real export must fail, not select fixture words
        (
            here.join("image/lexer-image.json"),
            here.join("image/lexer-image.words"),
            false,
        )
    };
    let image = image.canonicalize().expect("image manifest");
    let words = words
        .canonicalize()
        .expect("independent literal words export");
    // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — same-serializer agreement cannot authenticate the deployed files
    if !standin {
        let validated = Command::new("lake")
            .args(["exe", "literal-receipt"])
            .env("LEAN_NUM_THREADS", "1")
            .current_dir(here.join("../../../validator"))
            .output()
            .expect("run Lean audit and kernel replay through lake exe literal-receipt");
        assert!(
            validated.status.success(),
            "Lean literal receipt failed:\n{}{}",
            String::from_utf8_lossy(&validated.stdout),
            String::from_utf8_lossy(&validated.stderr)
        );
        let checked = Command::new("python3")
            .arg("-I")
            .arg(here.join("check_literal.py"))
            .arg("--manifest")
            .arg(&image)
            .arg("--words")
            .arg(&words)
            .output()
            .expect("run independent Lean literal checker with Python 3");
        assert!(
            checked.status.success(),
            "independent Lean literal check failed:\n{}{}",
            String::from_utf8_lossy(&checked.stdout),
            String::from_utf8_lossy(&checked.stderr)
        );
        println!(
            "cargo:warning={}",
            String::from_utf8_lossy(&checked.stdout).trim()
        );
    }
    let text = fs::read_to_string(&image).expect("read manifest");
    let manifest = manifest::Manifest::parse(&text).expect("valid image manifest");
    let literal = fs::read_to_string(&words).expect("read literal words");
    let extent = manifest
        .check_literal(&literal)
        .expect("manifest equals independent literal export")
        .len();
    let standin = standin || manifest.frozen_program_hash.starts_with("STANDIN");
    if standin {
        println!("cargo:warning=arm-d uses STANDIN ONLY, NOT THE LEXER (no theorem)");
    }
    let object = out.join("lexer-image.o");
    fs::write(
        &object,
        writer::object(&manifest).expect("serialize Mach-O"),
    )
    .expect("write object");
    fs::write(
        out.join("image.rs"),
        format!(
            r#"
pub const MANIFEST_TEXT: &str = include_str!({image:?});
pub const LITERAL_TEXT: &str = include_str!({words:?});
pub const IS_STANDIN: bool = {standin};
extern "C" {{
    #[link_name = "{symbol}"] pub static IMAGE_START: [u8; {extent}];
    #[link_name = "{symbol}_end"] pub static IMAGE_END: u8;
}}
"#,
            image = image,
            words = words,
            symbol = manifest.symbol
        ),
    )
    .expect("write bindings");
    println!("cargo:rustc-link-arg={}", object.display());
    for path in [
        image,
        words,
        here.join("check_literal.py"),
        here.join("image/literal-receipt.json"),
        here.join("../../../validator/Validator"),
        here.join("../../../validator/Validator.lean"),
        here.join("../../../validator/lean-toolchain"),
        here.join("../../../validator/lakefile.toml"),
        here.join("../../../validator/lake-manifest.json"),
        here.join("../../../showcase/lexer/fragment/ir"),
        here.join("image"),
        here.join("src/writer.rs"),
        here.join("src/manifest.rs"),
        here.join("src/json.rs"),
        here.join("src/digest.rs"),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    for key in ["ARM_D_IMAGE", "ARM_D_WORDS", "ARM_D_STANDIN"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
}
