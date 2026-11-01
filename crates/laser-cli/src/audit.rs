//! @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — publish the artifact boundary, with receipt provenance.
use crate::output::{Output, record};
use laser_core::{
    Json,
    sha256::{Sha256, sha256_hex},
};
use std::{
    collections::BTreeSet,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) const EVIDENCE_PATHS: &[&str] = &[
    "validator/conformance/RECORD.md",
    "validator/Validator/Arm64/README.md",
    "showcase/lexer/CONTRACT.md",
    "validator-s4v2r/S4L-GATE-REPORT.md",
];
const ISA_FILES: &[&str] = &[
    "Core.lean",
    "Arm64.lean",
    "Arm64/Types.lean",
    "Arm64/Decode.lean",
    "Arm64/ALU.lean",
    "Arm64/Memory.lean",
    "Arm64/Neon.lean",
    "Arm64/Exec.lean",
];
const LINUX_VM_RECORD: &str = "showcase/lexer/bench/recorded/2026-10-26-studio-a-linux-vm-s5.md";

#[path = "audit_s6.rs"]
pub(super) mod s6;

pub(crate) struct Image {
    pub name: &'static str,
    pub package: &'static str,
    pub audit: &'static str,
    pub headline: &'static str,
    pub literal: &'static str,
    pub pins: &'static str,
}
impl Image {
    pub fn select(name: &str) -> Result<Self, String> {
        let (package, audit, headline, literal, pins) = match name {
            "s3" => (
                "validator",
                "Validator.S3.Axioms",
                "Validator.S3.lexer_encoded_refines",
                "Validator.Lower.FragmentV1Alloc.lexerImage_words_literal",
                "Validator/S3/StatementPins.lean",
            ),
            "s4homes" => (
                "validator-s4homes",
                "S4Homes.Axioms",
                "Validator.Lower.FragmentV1.S4Homes.lexer_encoded_refines",
                "Validator.Lower.FragmentV1.S4Homes.lexerImage_words_literal",
                "S4Homes/StatementPins.lean",
            ),
            "s4recipe" => (
                "validator-s4homes",
                "S4Homes.Axioms",
                "Validator.Lower.FragmentV1.S4Homes.Recipe.lexer_encoded_refines",
                "Validator.Lower.FragmentV1.S4Homes.Recipe.lexerImage_words_literal",
                "S4Homes/StatementPins.lean",
            ),
            "s4v2" => (
                "validator-s4v2r",
                "S4V2R.Axioms",
                "S4V2R.V2.lexer_shape_recipe_refines",
                "S4V2R.V2.shapeRecipeImage_words_literal",
                "S4V2R/StatementPins.lean",
            ),
            "s4lite" => (
                "validator-s4v2r",
                "S4V2R.Axioms",
                "S4V2R.Lite.lexer_lite_recipe_refines",
                "S4V2R.Lite.liteRecipeImage_words_literal",
                "S4V2R/StatementPins.lean",
            ),
            "inline" => (
                "validator-inline",
                "SInline.Integration.Axioms",
                "SInline.lexer_inline_recipe_refines",
                "SInline.inlineRecipeImage_words_literal",
                "SInline/Integration/StatementPins.lean",
            ),
            "promote" => (
                "validator-promote",
                "SPromote.Integration.Axioms",
                "SPromote.lexer_promoted_refines",
                "SPromote.promotedImage_words_literal",
                "SPromote/Integration/StatementPins.lean",
            ),
            "clean" => (
                "validator-clean",
                "SClean.Integration.Axioms",
                "SClean.lexer_clean_refines",
                "SClean.cleanImage_words_literal",
                "SClean/Integration/StatementPins.lean",
            ),
            "tune" => (
                "validator-tune",
                "STune.Integration.Axioms",
                "STune.lexer_tuned_refines",
                "STune.tunedImage_words_literal",
                "STune/Integration/StatementPins.lean",
            ),
            "shape" => (
                "validator-shape",
                "SShape.Integration.Axioms",
                "SShape.lexer_shaped_refines",
                "SShape.shapedImage_words_literal",
                "SShape/Integration/StatementPins.lean",
            ),
            // @ref LLP 0002.003.001#714-the-direct-scan-image-proved — select the closed bridge theorem and its complete literal.
            "dscan" => (
                "validator-dscan",
                "SDscan.Integration.Axioms",
                "SDscan.Split.Bridge.lexer_dscan_refines",
                "SDscan.dscanImage_words_literal",
                "SDscan/Integration/StatementPins.lean",
            ),
            // @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — use the closed v2 instance and complete literal.
            "layout" => (
                "validator-layout",
                "Layout.Dscan.Integration.Axioms",
                "Layout.Dscan.lexer_layout_dscan_refines",
                "Layout.Dscan.layoutImage_words_literal",
                "Layout/Dscan/Integration/StatementPins.lean",
            ),
            _ => return Err("audit image must be s3, s4homes, s4recipe, s4lite, s4v2, inline, promote, clean, tune, shape, dscan or layout".into()),
        };
        let name = match name {
            "s3" => "s3",
            "s4homes" => "s4homes",
            "s4recipe" => "s4recipe",
            "s4v2" => "s4v2",
            "s4lite" => "s4lite",
            "inline" => "inline",
            "promote" => "promote",
            "clean" => "clean",
            "tune" => "tune",
            "shape" => "shape",
            "dscan" => "dscan",
            "layout" => "layout",
            _ => unreachable!("validated image selection"),
        };
        Ok(Self {
            name,
            package,
            audit,
            headline,
            literal,
            pins,
        })
    }
    pub fn directory(&self) -> String {
        format!(
            "showcase/lexer/arm-d/image/{}",
            if self.name == "s3" { "" } else { self.name }
        )
        .trim_end_matches('/')
        .into()
    }
    pub fn receipt_exe(&self) -> String {
        if self.name == "s3" {
            "literal-receipt".into()
        } else {
            format!("{}-receipt", self.name)
        }
    }
    pub fn headline_source(&self) -> &'static str {
        match self.name {
            "s3" => "validator/Validator/S3.lean",
            "s4homes" => "validator-s4homes/S4Homes/Attempt.lean",
            "s4recipe" => "validator-s4homes/S4Homes/Recipe/Headline.lean",
            "s4v2" => "validator-s4v2r/S4V2R/V2/Headline.lean",
            "s4lite" => "validator-s4v2r/S4V2R/Lite/Headline.lean",
            "inline" => "validator-inline/SInline/Complete.lean",
            "promote" => "validator-promote/SPromote/Headline.lean",
            "clean" => "validator-clean/SClean/Headline.lean",
            "tune" => "validator-tune/STune/Headline.lean",
            "shape" => "validator-shape/SShape/Headline.lean",
            "dscan" => "validator-dscan/SDscan/Split/Bridge/Headline.lean",
            "layout" => "validator-layout/Layout/Dscan/Proved.lean",
            _ => unreachable!("validated image selection"),
        }
    }
    // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — route (b) shares the same serial literal/replay driver.
    pub fn source_audit_trace(&self) -> String {
        if matches!(
            self.name,
            "inline" | "promote" | "clean" | "tune" | "shape" | "dscan" | "layout"
        ) {
            "validator-inline/.lake/build/lib/lean/SInline/Integration/Context.trace".into()
        } else {
            format!(
                "{}/.lake/build/lib/lean/{}.trace",
                self.package,
                self.audit
                    .replace("Axioms", "SourceAudit")
                    .replace('.', "/")
            )
        }
    }
    pub fn replay_source(&self) -> String {
        if matches!(
            self.name,
            "inline" | "promote" | "clean" | "tune" | "shape" | "dscan" | "layout"
        ) {
            "validator-inline/SInline/Integration/Receipt.lean".into()
        } else {
            format!(
                "{}/{}.lean",
                self.package,
                self.audit
                    .replace("Axioms", "KernelReplay")
                    .replace('.', "/")
            )
        }
    }
    pub fn supporting(&self) -> Vec<&'static str> {
        let mut names = vec![
            "Validator.Showcase.FragmentV1.FragmentV1Machine.run_projection",
            "Validator.Showcase.FragmentV1.FragmentV1Machine.universal_coverage",
            "Validator.Lower.FragmentV1.refinesAt_of_raw_completion",
            "Validator.Lower.FragmentV1.raw_run_of_completion",
            "Validator.Lower.FragmentV1.completed_run_abi",
        ];
        if self.name == "layout" {
            names.push("Layout.Dscan.headline");
        }
        if self.name == "s3" {
            names.extend(["Validator.S3.lexer_arm64_run", "Validator.S3.lexer_abi"]);
        }
        names
    }
}

pub(crate) fn execute(name: &str, mode: Option<&str>, out: &mut Output<'_>) -> Result<i32, String> {
    let root = repository_root()?;
    let text = if name == "s6" {
        if mode.is_some() {
            s6::fresh(&root, mode == Some("--refresh"))?;
        }
        s6::standalone_report(&root, mode.is_some())?
    } else {
        let image = Image::select(name)?;
        if mode.is_some() {
            crate::audit_check::fresh(&root, &image, mode == Some("--refresh"))?;
        }
        report(&root, &image, mode.is_some())?
    };
    let mut result = record("audit", &laser_core::revision_of(&[]));
    result.set("image", name);
    result.set("text", text);
    out.emit(result);
    Ok(0)
}

fn repository_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    for start in [&cwd, &exe] {
        for root in start.ancestors() {
            if root.join("showcase/lexer/arm-d/check_literal.py").is_file()
                && root.join("validator/lakefile.toml").is_file()
            {
                return Ok(root.to_path_buf());
            }
        }
    }
    Err("run laser audit inside a Laser repository checkout".into())
}

pub(crate) fn read(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    fs::read(root.join(path)).map_err(|e| format!("{path}: {e}"))
}
pub(crate) fn json(root: &Path, path: &str) -> Result<Json, String> {
    let bytes = read(root, path)?;
    let text = std::str::from_utf8(&bytes).map_err(|e| format!("{path}: {e}"))?;
    let value = Json::parse(text).map_err(|e| format!("{path}: {e:?}"))?;
    unique_keys(&value).map_err(|e| format!("{path}: {e}"))?;
    Ok(value)
}

// Check every object, including objects in arrays and fields we do not consume.
// Different JSON readers must not be able to disagree on receipt field values.
fn unique_keys(value: &Json) -> Result<(), String> {
    match value {
        Json::Object(entries) => {
            let mut keys = BTreeSet::new();
            for (key, value) in entries {
                require(keys.insert(key), &format!("duplicate JSON field {key:?}"))?;
                unique_keys(value)?;
            }
        }
        Json::Array(values) => {
            for value in values {
                unique_keys(value)?;
            }
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn check_toolchains(
    root: &Path,
    image: &Image,
    source_receipt: &Json,
) -> Result<Vec<u8>, String> {
    unique_keys(source_receipt)?;
    let selected = format!("{}/lean-toolchain", image.package);
    let bytes = read(root, &selected)?;
    let hashes = source_receipt
        .get("sha256")
        .and_then(Json::as_object)
        .ok_or("literal receipt lacks hashes")?;
    require(
        hashes.iter().any(|(path, _)| path == &selected),
        "literal receipt lacks selected package toolchain",
    )?;
    for (path, _) in hashes {
        if Path::new(path).file_name().and_then(|s| s.to_str()) == Some("lean-toolchain") {
            require(
                read(root, path)? == bytes,
                &format!("{path} differs from selected package toolchain {selected}"),
            )?;
        }
    }
    Ok(bytes)
}
pub(crate) fn string<'a>(value: &'a Json, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Json::as_str)
        .ok_or_else(|| format!("audit receipt lacks string {key}"))
}
pub(crate) fn array<'a>(value: &'a Json, key: &str) -> Result<&'a [Json], String> {
    value
        .get(key)
        .and_then(Json::as_array)
        .ok_or_else(|| format!("audit receipt lacks array {key}"))
}
pub(crate) fn require(ok: bool, message: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(message.into()) }
}
pub(crate) fn process(root: &Path, cmd: &str, args: &[&str]) -> Result<String, String> {
    let result = Command::new(cmd)
        .args(args)
        .current_dir(root)
        .env("LEAN_NUM_THREADS", "1")
        .output()
        .map_err(|e| format!("{cmd}: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    if result.status.success() {
        Ok(text.trim().to_owned())
    } else {
        Err(format!("{cmd} {} failed:\n{text}", args.join(" ")))
    }
}

pub(crate) fn literal_check(root: &Path, image: &Image) -> Result<String, String> {
    // Reuse the independently bounds-checked literal parser and complete source-set check.
    process(
        root,
        "python3",
        &[
            "-I",
            "showcase/lexer/arm-d/check_literal.py",
            "--image",
            image.name,
        ],
    )
}

fn file_line(root: &Path, path: &str, text: &mut String) -> Result<(), String> {
    writeln!(text, "  {path} sha256={}", sha256_hex(&read(root, path)?)).unwrap();
    Ok(())
}
fn utf8_path(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| "directory hash requires UTF-8 paths".into())
}
fn files(root: &Path, directory: &str, extension: &str) -> Result<Vec<String>, String> {
    fn walk(
        root: &Path,
        directory: &Path,
        extension: &str,
        result: &mut Vec<String>,
    ) -> Result<(), String> {
        require(
            !fs::symlink_metadata(directory)
                .map_err(|e| format!("{}: {e}", directory.display()))?
                .file_type()
                .is_symlink(),
            &format!("directory hash rejects symlink {}", directory.display()),
        )?;
        for entry in fs::read_dir(directory).map_err(|e| format!("{}: {e}", directory.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let ty = entry.file_type().map_err(|e| e.to_string())?;
            require(
                !ty.is_symlink(),
                &format!("directory hash rejects symlink {}", path.display()),
            )?;
            let name = entry.file_name();
            let name = utf8_path(Path::new(&name))?;
            if name.starts_with('.') || matches!(name, "target" | "raw") {
                continue;
            }
            if ty.is_dir() {
                walk(root, &path, extension, result)?;
            } else if ty.is_file() && path.extension().is_some_and(|e| e == extension) {
                result.push(
                    utf8_path(path.strip_prefix(root).map_err(|e| e.to_string())?)?.to_owned(),
                );
            }
        }
        Ok(())
    }
    let mut result = vec![];
    walk(root, &root.join(directory), extension, &mut result)?;
    result.sort();
    Ok(result)
}

fn hash_tree_entry(hash: &mut Sha256, path: &str, bytes: &[u8]) {
    hash.update(&(path.len() as u64).to_be_bytes());
    hash.update(path.as_bytes());
    hash.update(&(bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

fn tree_line(
    root: &Path,
    directory: &str,
    extension: &str,
    text: &mut String,
) -> Result<(), String> {
    let paths = files(root, directory, extension)?;
    let mut hash = Sha256::new();
    for path in &paths {
        let bytes = read(root, path)?;
        hash_tree_entry(
            &mut hash,
            path.strip_prefix(directory)
                .unwrap()
                .trim_start_matches('/'),
            &bytes,
        );
    }
    writeln!(
        text,
        "  {directory}/ (*.{extension}, {} files) root-sha256={}",
        paths.len(),
        hash.finish_hex()
    )
    .unwrap();
    Ok(())
}

pub(crate) fn evidence_hashes(root: &Path) -> Result<Json, String> {
    let mut hashes = Json::object();
    for path in EVIDENCE_PATHS {
        hashes.set(*path, sha256_hex(&read(root, path)?));
    }
    Ok(hashes)
}

pub(crate) fn validate_receipt(
    root: &Path,
    image: &Image,
    receipt: &Json,
    literal: &[u8],
) -> Result<(), String> {
    unique_keys(receipt)?;
    require(
        receipt.get("evidenceSha256") == Some(&evidence_hashes(root)?),
        "audit evidence changed; review it and run --refresh",
    )?;
    require(
        string(receipt, "format")? == "laser-audit-receipt-v1",
        "unknown audit receipt format",
    )?;
    require(
        string(receipt, "image")? == image.name,
        "audit receipt selects a different image",
    )?;
    require(
        string(receipt, "literalReceiptSha256")? == sha256_hex(literal),
        "audit receipt is stale: literal receipt changed; run laser audit IMAGE --refresh",
    )?;
    require(
        string(receipt, "headline")? == image.headline,
        "audit receipt selects a different headline",
    )?;
    require(
        string(receipt, "literalTheorem")? == image.literal,
        "audit receipt selects a different literal theorem",
    )?;
    let axioms = array(receipt, "axiomReports")?;
    let names = [image.headline, image.literal]
        .into_iter()
        .chain(image.supporting());
    require(
        axioms.len() == 2 + image.supporting().len(),
        "audit receipt has an incomplete axiom report",
    )?;
    for (index, (report, name)) in axioms.iter().zip(names).enumerate() {
        require(
            string(report, "name")? == name,
            "audit receipt axiom report selects a different declaration",
        )?;
        let actual = array(report, "axioms")?
            .iter()
            .map(Json::as_str)
            .collect::<Vec<_>>();
        let standard = [
            Some("propext"),
            Some("Classical.choice"),
            Some("Quot.sound"),
        ];
        require(
            actual.iter().all(|name| standard.contains(name))
                && actual
                    == standard
                        .iter()
                        .copied()
                        .filter(|name| actual.contains(name))
                        .collect::<Vec<_>>(),
            "audit requires only distinct standard axioms",
        )?;
        if index == 0 {
            require(
                actual == standard,
                "headline requires exactly propext, Classical.choice, Quot.sound",
            )?;
        }
    }
    require(
        receipt.get("admissions").and_then(Json::as_i64) == Some(0),
        "audit receipt contains admissions",
    )?;
    for field in ["reachableDeclarations", "ownedDeclarations", "leanSources"] {
        require(
            receipt
                .get(field)
                .and_then(Json::as_i64)
                .is_some_and(|n| n > 0),
            "audit receipt lacks declaration/source counts",
        )?;
    }
    let expected = format!(
        "{} : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 {}.toArtifact",
        image.headline,
        image.literal.strip_suffix("_words_literal").unwrap()
    );
    // @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the original theorem names the literal candidate, not the integration alias.
    let expected = if image.name == "layout" {
        format!(
            "{} : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 (Layout.Dscan.Candidate.mk Layout.Dscan.SliceG.words Layout.Dscan.SliceG.map).image.toArtifact",
            image.headline
        )
    } else {
        expected
    };
    let statement = string(receipt, "statement")?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    require(
        statement == expected,
        "audit receipt differs from the exact unconditional canonical statement",
    )?;
    require(
        string(receipt, "replay")? == "passed (bounded; imported objects trusted)",
        "audit receipt has no bounded replay result",
    )?;
    Ok(())
}

fn record_cell(record: &str, label: &str) -> Result<String, String> {
    record
        .lines()
        .find_map(|line| {
            let mut cells = line.split('|').map(str::trim);
            (cells.next()? == "" && cells.next()? == label)
                .then(|| cells.next().unwrap_or("").to_owned())
        })
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("conformance record lacks {label}"))
}

fn check_isa_revision(root: &Path, record: &str, revision: &str) -> Result<(), String> {
    for file in ISA_FILES {
        let path = format!("validator/Validator/{file}");
        let pinned = record_cell(record, &format!("`{path}`"))?;
        require(
            pinned.trim_matches('`') == sha256_hex(&read(root, &path)?),
            &format!("{path} differs from hardware conformance revision {revision}"),
        )?;
    }
    Ok(())
}

fn report(root: &Path, image: &Image, fresh: bool) -> Result<String, String> {
    let directory = image.directory();
    let literal_path = format!("{directory}/literal-receipt.json");
    let audit_path = format!("{directory}/audit-receipt.json");
    let literal = read(root, &literal_path)?;
    let receipt = json(root, &audit_path)?;
    validate_receipt(root, image, &receipt, &literal)?;
    let source_receipt = json(root, &literal_path)?;
    let toolchain = check_toolchains(root, image, &source_receipt)?;
    let checked = literal_check(root, image)?;
    let conformance = String::from_utf8(read(root, "validator/conformance/RECORD.md")?)
        .map_err(|e| e.to_string())?;
    let revision = conformance
        .split('`')
        .find(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("conformance record lacks harness/form revision")?;
    check_isa_revision(root, &conformance, revision)?;
    let manifest = json(root, &format!("{directory}/lexer-image.json"))?;
    let mut text = format!("Laser proved lexer audit: {}\n", image.name);
    writeln!(text, "[now] {checked}").unwrap();
    writeln!(
        text,
        "[now] All {} receipt file hashes and the exact Lean source set match current bytes.",
        source_receipt
            .get("sha256")
            .and_then(Json::as_object)
            .ok_or("literal receipt lacks hashes")?
            .len()
    )
    .unwrap();
    writeln!(
        text,
        "[receipt] Lean results captured {}; {}.",
        string(&receipt, "capturedUtc")?,
        if fresh {
            "fresh check passed now"
        } else {
            "Lean not rerun; use --check"
        }
    )
    .unwrap();
    file_line(root, &literal_path, &mut text)?;
    file_line(root, &audit_path, &mut text)?;
    writeln!(text, "[now] Audit provenance (reporting evidence):").unwrap();
    file_line(
        root,
        &format!("{}/{}", image.package, image.pins),
        &mut text,
    )?;
    file_line(
        root,
        &format!("{}/{}.lean", image.package, image.audit.replace('.', "/")),
        &mut text,
    )?;
    file_line(root, &image.replay_source(), &mut text)?;
    writeln!(
        text,
        "[receipt] Headline statement (Lean #check, full names):\n{}",
        string(&receipt, "statement")?
    )
    .unwrap();
    for report in array(&receipt, "axiomReports")? {
        let name = string(report, "name")?;
        let axioms = array(report, "axioms")?
            .iter()
            .map(|a| a.as_str().unwrap_or("INVALID"))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(text, "[receipt] #print axioms {name}\n  [{axioms}]").unwrap();
    }
    writeln!(text, "[receipt] {}: zero admissions; {} reachable declarations; {} owned declarations; {} Lean sources.", image.audit,
        receipt.get("reachableDeclarations").unwrap().to_string_compact(), receipt.get("ownedDeclarations").unwrap().to_string_compact(), receipt.get("leanSources").unwrap().to_string_compact()).unwrap();
    writeln!(
        text,
        "[receipt] Bounded kernel replay: {}. Full closure is a separate integration check.",
        string(&receipt, "replay")?
    )
    .unwrap();
    writeln!(
        text,
        "[now] Trusted base (LLP 0002.003 §3.1 after S6; hashes identify current repository bytes):"
    )
    .unwrap();
    writeln!(
        text,
        "1. Lean kernel: {} (external toolchain; kernel source is not vendored).",
        String::from_utf8_lossy(&toolchain).trim()
    )
    .unwrap();
    let toolchain_path = format!("{}/lean-toolchain", image.package);
    file_line(root, &toolchain_path, &mut text)?;
    writeln!(text, "  [now] Every lean-toolchain in the receipt source set is byte-identical to {toolchain_path}.").unwrap();
    writeln!(text, "2. Arm64 instruction semantics: current content revision is pinned by these file hashes; the conformance record is finite hardware evidence.").unwrap();
    writeln!(
        text,
        "  [now] ISA source bytes match recorded revision {revision} (conformance record SHA-256 pins)."
    )
    .unwrap();
    for path in ISA_FILES {
        file_line(root, &format!("validator/Validator/{path}"), &mut text)?;
    }
    file_line(root, "validator/conformance/RECORD.md", &mut text)?;
    file_line(root, "validator/Validator/Arm64/README.md", &mut text)?;
    writeln!(
        text,
        "  Recorded machine: {}",
        record_cell(&conformance, "Machine")?
    )
    .unwrap();
    writeln!(
        text,
        "  Recorded result: {}",
        record_cell(&conformance, "**Result**")?
    )
    .unwrap();
    writeln!(text, "  Recorded harness/form revision: {revision}. Unaligned Normal memory at EL0 is assumed; Linux hardware conformance is not recorded.").unwrap();
    writeln!(
        text,
        "3. Fragment semantics, concrete machine/ghost/safety relation, and theorem statement:"
    )
    .unwrap();
    for path in [
        "Fragment.lean",
        "FragmentV1.lean",
        "FragmentV1Eval.lean",
        "FragmentV1Exec.lean",
        "FragmentV1Check.lean",
        "FragmentV1Relation.lean",
        "FragmentV1Machine.lean",
    ] {
        file_line(
            root,
            &format!("validator/Validator/Showcase/{path}"),
            &mut text,
        )?;
    }
    file_line(root, image.headline_source(), &mut text)?;
    file_line(
        root,
        "validator/Validator/Lower/AccessTrace.lean",
        &mut text,
    )?;
    writeln!(text, "4. Frozen fragment IR is the proved intermediate program on the S6 source-to-image route; goldens remain evidence:").unwrap();
    tree_line(root, "showcase/lexer/fragment/ir", "lean", &mut text)?;
    file_line(root, "validator/Validator/Showcase/LexerS3.lean", &mut text)?;
    writeln!(
        text,
        "  Frozen IR plus LexerS3 frame adaptation: frozenProgramHash={}",
        string(&manifest, "frozenProgramHash")?
    )
    .unwrap();
    tree_line(root, "showcase/lexer/fragment", "lsr", &mut text)?;
    tree_line(root, "ladder/02-lexer/fixtures", "jsonl", &mut text)?;
    tree_line(root, "ladder/02-lexer/fixtures", "exact", &mut text)?;
    writeln!(text, "5. Entry contract: InputContract, MachineEntry and ArtifactEntryFor in the relation/machine files above; layouts and padding:").unwrap();
    file_line(root, "showcase/lexer/CONTRACT.md", &mut text)?;
    writeln!(
        text,
        "  {} -> {}",
        string(&manifest, "entryRegisters")?,
        string(&manifest, "resultRegisters")?
    )
    .unwrap();
    writeln!(text, "  [recorded] Entry-contract summary: valid UTF-8; n <= 16777214; 64 LF padding bytes; tokenCapacity >= 2*n+1 and < 2^53; contractual alignment/disjointness/no-wrap; private frame {} bytes, alignment {}.", manifest.get("frameBytes").ok_or("no frameBytes")?.to_string_compact(), manifest.get("frameAlign").ok_or("no frameAlign")?.to_string_compact()).unwrap();
    writeln!(text, "  [recorded] Layout summary: Token 16 bytes/alignment 4 (start@0, end@4, line@8, col_kind@12: u32); 20 Refusals, each 12 bytes/alignment 4 (id@0, line@4, col@8: u32); two 5793-element Level arrays, stride 16/alignment 8 (indent@0: u64, attributes@8: bool).").unwrap();
    s6::report(root, image, fresh, &mut text)?;
    writeln!(text, "  [now] Front-end files — not trusted for this bound fragment. They produce the frozen IR; no theorem depends on how they do it:").unwrap();
    for path in [
        "crates/laser-core/src",
        "crates/laser-syntax/src",
        "crates/laser-sema/src",
        "crates/laser-native/src/fragment",
    ] {
        tree_line(root, path, "rs", &mut text)?;
    }
    for path in [
        "crates/laser-cli/src/commands.rs",
        "crates/laser-cli/src/input.rs",
        "crates/laser-cli/src/fragment.rs",
        "crates/laser-native/src/fragment.rs",
    ] {
        file_line(root, path, &mut text)?;
    }
    writeln!(
        text,
        "7. Loader: macOS deployment trusts dyld to map the Mach-O image."
    )
    .unwrap();
    writeln!(text, "  Linux deployment trusts the Linux kernel's ELF loader and static musl startup (rcrt1 / __dls2) to map the ELF image; see showcase/lexer/arm-d/README.md, Linux Arm64.").unwrap();
    writeln!(text, "  Each loader/startup is trusted only for its deployment; external components are not vendored or authenticated by this audit.").unwrap();
    writeln!(text, "[now] Image and mandatory literal equality:").unwrap();
    file_line(root, &format!("{directory}/lexer-image.words"), &mut text)?;
    let count = array(&manifest, "words")?.len();
    writeln!(
        text,
        "  {count} words; {} bytes; LE image sha256={}",
        count * 4,
        string(&manifest, "wordsSha256")?
    )
    .unwrap();
    writeln!(
        text,
        "  Literal theorem: {} (full word list; equality checked now by check_literal.py).",
        image.literal
    )
    .unwrap();
    let literal_source = match image.name {
        "s3" => "validator/Validator/Lower/FragmentV1Alloc/Literal.lean",
        "s4homes" => "validator-s4homes/S4Homes/Literal.lean",
        "s4recipe" => "validator-s4homes/S4Homes/Recipe/Literal.lean",
        "s4v2" => "validator-s4v2r/S4V2R/V2/Literal.lean",
        "s4lite" => "validator-s4v2r/S4V2R/Lite/Literal.lean",
        "inline" => "validator-inline/SInline/Integration/Literal.lean",
        "promote" => "validator-promote/SPromote/Integration/Literal.lean",
        "clean" => "validator-clean/SClean/Integration/Literal.lean",
        "tune" => "validator-tune/STune/Integration/Literal.lean",
        "shape" => "validator-shape/SShape/Integration/Literal.lean",
        "dscan" => "validator-dscan/SDscan/Integration/Literal.lean",
        "layout" => "validator-layout/Layout/Dscan/Integration/Literal.lean",
        _ => unreachable!("validated image selection"),
    };
    file_line(root, literal_source, &mut text)?;
    writeln!(text, "[boundary] Not trusted: compiler, allocator, encoder, writer, C compiler, LLVM, rustc, assembler, linker.").unwrap();
    writeln!(text, "[evidence] Deployment: complete file extent and complete loaded extent (including pool/padding) must equal the literal at the exact address called; hashes alone do not establish equality.").unwrap();
    file_line(root, "showcase/lexer/arm-d/src/adapter.rs", &mut text)?;
    file_line(root, "showcase/lexer/arm-d/src/extractor.rs", &mut text)?;
    file_line(root, "showcase/lexer/arm-d/src/elf_extractor.rs", &mut text)?;
    file_line(root, "validator-s4v2r/S4L-GATE-REPORT.md", &mut text)?;
    writeln!(
        text,
        "  That report records macOS file/loaded checks for the original five S3/S4 images."
    )
    .unwrap();
    writeln!(text, "  [recorded] Linux VM on Studio A (orchestrator report): the original five S3/S4 images passed ELF file/loaded equality, 32 goldens and span equality on 310 dev + 310 held-out inputs; record: {LINUX_VM_RECORD}.").unwrap();
    if root.join(LINUX_VM_RECORD).is_file() {
        file_line(root, LINUX_VM_RECORD, &mut text)?;
    } else {
        writeln!(text, "  Linux VM record is pending integration in this checkout; the result above is supplied by the orchestrator.").unwrap();
    }
    writeln!(text, "  These are recorded deployment evidence, not a proof of the OS, harness or benchmark; deployment checks were not rerun by this command. Linux hardware conformance of the ISA semantics is not recorded.").unwrap();
    writeln!(text, "[now] Directory hashes: sorted relative UTF-8 paths; each entry is u64 big-endian path byte length, path bytes, u64 big-endian content byte length, exact file bytes; recursive, excluding dot paths, target/ and raw/; encountered symlinks and non-UTF-8 paths fail.").unwrap();
    Ok(text.trim_end().into())
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
