// @ref LLP 0002.003#36-benchmark-discipline — link one unmodified image into the common harness
#![allow(dead_code)]
#[path = "src/digest.rs"]
mod digest;
#[path = "src/elf_writer.rs"]
mod elf_writer;
#[path = "src/json.rs"]
mod json;
#[path = "src/manifest.rs"]
mod manifest;
#[path = "src/writer.rs"]
mod writer;
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    assert!(
        matches!(target_os.as_str(), "macos" | "linux"),
        "arm-d requires macOS or Linux"
    );
    assert_eq!(
        env::var("CARGO_CFG_TARGET_ARCH").unwrap(),
        "aarch64",
        "arm-d requires ARM64"
    );
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let selection = env::var_os("ARM_D_IMAGE");
    let words = env::var_os("ARM_D_WORDS");
    let force_standin = env::var_os("ARM_D_STANDIN").is_some();
    // [inferred] Measurement-only escape hatch; never authenticates an image.
    let experiment = env::var_os("ARM_D_UNPROVED_EXPERIMENT").is_some();
    assert!(
        !force_standin || (selection.is_none() && words.is_none()),
        "ARM_D_STANDIN conflicts with explicit exports"
    );
    // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — each named image selects its own literal receipt and exact exported bytes.
    let named_image = match selection.as_deref().and_then(|value| value.to_str()) {
        Some("s3") => Some(("s3", "validator", "literal-receipt")),
        Some("s4homes") => Some(("s4homes", "validator-s4homes", "s4homes-receipt")),
        Some("s4recipe") => Some(("s4recipe", "validator-s4homes", "s4recipe-receipt")),
        Some("s4lite") => Some(("s4lite", "validator-s4v2r", "s4lite-receipt")),
        Some("s4v2") => Some(("s4v2", "validator-s4v2r", "s4v2-receipt")),
        Some("inline") => Some(("inline", "validator-inline", "inline-receipt")),
        Some("promote") => Some(("promote", "validator-promote", "promote-receipt")),
        Some("clean") => Some(("clean", "validator-clean", "clean-receipt")),
        Some("tune") => Some(("tune", "validator-tune", "tune-receipt")),
        Some("shape") => Some(("shape", "validator-shape", "shape-receipt")),
        // @ref LLP 0002.003.001#714-the-direct-scan-image-proved — link the audited direct-scan words through the common harness.
        Some("dscan") => Some(("dscan", "validator-dscan", "dscan-receipt")),
        // @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — link the proved v2 layout through the audited path.
        Some("layout") => Some(("layout", "validator-layout", "layout-receipt")),
        _ => None,
    };
    let (selected_name, package, receipt) =
        named_image.unwrap_or(("s3", "validator", "literal-receipt"));
    let named = named_image.is_some();
    assert!(
        !experiment || (!named && selection.is_some() && words.is_some() && !force_standin),
        "ARM_D_UNPROVED_EXPERIMENT requires explicit experimental JSON and words paths"
    );
    let route = [
        "inline", "promote", "clean", "tune", "shape", "dscan", "layout",
    ];
    let v2r = !matches!(selected_name, "s3" | "s4homes" | "s4recipe");
    let (image, words, standin) = if named {
        assert!(
            words.is_none(),
            "named ARM_D_IMAGE must not set ARM_D_WORDS"
        );
        let directory = if selected_name != "s3" {
            here.join("image").join(selected_name)
        } else {
            here.join("image")
        };
        (
            directory.join("lexer-image.json"),
            directory.join("lexer-image.words"),
            false,
        )
    } else if let Some(image) = selection {
        (
            PathBuf::from(image),
            PathBuf::from(words.expect("set both ARM_D_IMAGE and ARM_D_WORDS")),
            false,
        )
    } else {
        assert!(words.is_none(), "set both ARM_D_IMAGE and ARM_D_WORDS");
        let directory = if force_standin {
            here.join("image/standin")
        } else {
            here.join("image")
        };
        (
            directory.join("lexer-image.json"),
            directory.join("lexer-image.words"),
            force_standin,
        )
    };
    let image = image.canonicalize().expect("image manifest");
    let words = words
        .canonicalize()
        .expect("independent literal words export");
    if experiment {
        let raw = here
            .join("experiments/raw")
            .canonicalize()
            .expect("experiment raw directory");
        assert!(
            image.starts_with(&raw) && words.starts_with(&raw),
            "experiment files must be under experiments/raw"
        );
        println!(
            "cargo:warning=UNPROVED EXPERIMENT: NO THEOREM OR RECEIPT; literal/file/loaded equality only"
        );
    }
    // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — same-serializer agreement cannot authenticate the deployed files
    if !standin && !experiment {
        let validated = Command::new("lake")
            .args(["exe", receipt])
            .env("LEAN_NUM_THREADS", "1")
            .env("LAKE_JOBS", "1")
            .current_dir(here.join("../../..").join(package))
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
            .args(["--image", selected_name])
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
    // @ref LLP 0002.003#37-linux-on-arm64 — only the container changes; every image byte stays literal
    let packaged = if target_os == "linux" {
        elf_writer::object(&manifest).expect("serialize ELF")
    } else {
        writer::object(&manifest).expect("serialize Mach-O")
    };
    fs::write(&object, packaged).expect("write object");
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
        here.join("src/elf_writer.rs"),
        here.join("src/manifest.rs"),
        here.join("src/json.rs"),
        here.join("src/digest.rs"),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    if selected_name != "s3" {
        for path in [
            "../../../validator-s4homes/S4Homes",
            "../../../validator-s4homes/lean-toolchain",
            "../../../validator-s4homes/lakefile.toml",
            "../../../validator-s4homes/lake-manifest.json",
            "image/s4homes/literal-receipt.json",
            "image/s4recipe/literal-receipt.json",
        ] {
            println!("cargo:rerun-if-changed={}", here.join(path).display());
        }
    }
    if v2r {
        for path in [
            "../../../validator-s4shape/S4Shape",
            "../../../validator-s4shape/lean-toolchain",
            "../../../validator-s4shape/lakefile.toml",
            "../../../validator-s4shape/lake-manifest.json",
            "../../../validator-s4v2r/S4V2R",
            "../../../validator-s4v2r/lean-toolchain",
            "../../../validator-s4v2r/lakefile.toml",
            "../../../validator-s4v2r/lake-manifest.json",
            "experiments",
            "image/s4v2/literal-receipt.json",
            "image/s4lite/literal-receipt.json",
        ] {
            println!("cargo:rerun-if-changed={}", here.join(path).display());
        }
    }
    if let Some(index) = route.iter().position(|name| *name == selected_name) {
        for name in &route[..=index] {
            for file in ["lean-toolchain", "lakefile.toml", "lake-manifest.json"] {
                println!(
                    "cargo:rerun-if-changed={}",
                    here.join(format!("../../../validator-{name}/{file}"))
                        .display()
                );
            }
            let namespace = match *name {
                "inline" => "SInline",
                "promote" => "SPromote",
                "clean" => "SClean",
                "tune" => "STune",
                "shape" => "SShape",
                "dscan" => "SDscan",
                _ => "Layout",
            };
            println!(
                "cargo:rerun-if-changed={}",
                here.join(format!("../../../validator-{name}/{namespace}"))
                    .display()
            );
            println!(
                "cargo:rerun-if-changed={}",
                here.join(format!("image/{name}/literal-receipt.json"))
                    .display()
            );
        }
    }
    for key in [
        "ARM_D_IMAGE",
        "ARM_D_WORDS",
        "ARM_D_STANDIN",
        "ARM_D_UNPROVED_EXPERIMENT",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
    }
}
