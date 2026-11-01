//! @ref LLP 0002.003#4-sequence-gates-and-cost — S6 replaces front-end trust with explicit surface meaning and source binding.
use super::{Image, array, file_line, files, json, read, require, string};
use crate::audit_check::{axioms, between, count, lean_package, source_self_test};
use laser_core::{Json, sha256::sha256_hex};
use std::{fmt::Write, fs, path::Path};

pub(super) const RECEIPT: &str = "showcase/lexer/arm-d/image/s6/audit-receipt.json";
const PACKAGE: &str = "validator-s6final";
const ROOTS: &[&str] = &[
    "validator",
    "validator-s4homes",
    "validator-s4shape",
    "validator-s4v2r",
    "validator-inline",
    "validator-promote",
    "validator-clean",
    "validator-tune",
    "validator-shape",
    "validator-dscan",
    "validator-layout",
    "validator-s6",
    PACKAGE,
    "showcase/lexer/fragment/ir",
    "showcase/lexer/arm-d/experiments",
];
const PACKAGES: &[&str] = &[
    "validator",
    "validator-s4homes",
    "validator-s4shape",
    "validator-s4v2r",
    "validator-inline",
    "validator-promote",
    "validator-clean",
    "validator-tune",
    "validator-shape",
    "validator-dscan",
    "validator-layout",
    "validator-s6",
    PACKAGE,
];
// Definitions whose intended source meaning/boundary is trusted. Proof bodies
// in these files are kernel checked; their existence does not make them axioms.
const MEANING: &[&str] = &[
    "validator-s6/S6/SurfaceSyntax.lean",
    "validator-s6/S6/SurfaceRuntime.lean",
    "validator-s6/S6/SurfaceMachine.lean",
    "validator-s6/S6/SurfaceExact.lean",
    "validator-s6/S6/SurfacePaths.lean",
    "validator-s6/S6/SurfaceObservation.lean",
    "validator-s6/S6/SurfaceCallPaths.lean",
    "validator-s6/S6/SurfaceIdent.lean",
    "validator-s6/S6/SurfaceProgram.lean",
    "validator-s6/S6/SurfaceTerms.lean",
    "validator-s6/S6/SurfaceTermsScan.lean",
    "validator-s6/S6/SurfaceTermsNumber.lean",
    "validator-s6/S6/SurfaceTermsLexer.lean",
    "validator-s6/S6/SurfaceTyping.lean",
    "validator-s6/S6/Joint.lean",
    "validator-s6/S6/LexSpans/Entry.lean",
    "validator-s6/S6/Root/Entry.lean",
    "validator-s6/S6/Root/Source.lean",
    "validator-s6/S6/Root/IR.lean",
    "validator-s6/S6/Root/Refinement.lean",
    "validator/Validator/Showcase/LexerLeaf/Simple/TokenStores.lean",
    "validator/Validator/Showcase/LexerCore/Contracts.lean",
    // Joint predicates the S6 statements unfold to (review finding, Grok).
    "validator/Validator/Showcase/LexerLeaf/Contracts.lean",
    "validator/Validator/Showcase/FragmentV1Rules/Paths.lean",
    "validator/Validator/Showcase/FragmentV1Hoare.lean",
    "validator/Validator/Showcase/FragmentV1Lemmas.lean",
];
const NAMES: &[&str] = &[
    "S6.source_refines",
    "S6Final.s3_source_refines",
    "S6Final.s4homes_source_refines",
    "S6Final.s4recipe_source_refines",
    "S6Final.s4lite_source_refines",
    "S6Final.s4v2_source_refines",
    "S6Final.inline_source_refines",
    "S6Final.promote_source_refines",
    "S6Final.clean_source_refines",
    "S6Final.tune_source_refines",
    "S6Final.shape_source_refines",
    "S6Final.dscan_source_refines",
    "S6Final.layout_source_refines",
];
const IMAGES: &[&str] = &[
    "Validator.Lower.FragmentV1Alloc.lexerImage",
    "Validator.Lower.FragmentV1.S4Homes.lexerImage",
    "Validator.Lower.FragmentV1.S4Homes.Recipe.lexerImage",
    "S4V2R.Lite.liteRecipeImage",
    "S4V2R.V2.shapeRecipeImage",
    "SInline.inlineRecipeImage",
    "SPromote.promotedImage",
    "SClean.cleanImage",
    "STune.tunedImage",
    "SShape.shapedImage",
    "SDscan.dscanImage",
    "Layout.Dscan.layoutImage",
];
const ROUND_TRIPS: &str = "23/23 source round trips passed";
const REGRESSIONS: &str = "104/104 normalization and mutation regressions passed";

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn statement(index: usize) -> String {
    if index == 0 {
        // #check prints the type's forall/arrow form, rather than the source
        // declaration's named parameter syntax. Keep this exact, like the pins.
        "S6.source_refines : ∀ (image : Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact), Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 image → S6.Root.SourceRefines image".into()
    } else {
        format!(
            "{} : S6.Root.SourceRefines {}.toArtifact",
            NAMES[index],
            IMAGES[index - 1]
        )
    }
}

pub(super) fn lean_sources(root: &Path) -> Result<Vec<String>, String> {
    // @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — match the kernel-source inventory, including new unignored lane files.
    let output = super::process(
        root,
        "git",
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
        ],
    )?;
    let listed = output
        .split('\0')
        .filter(|path| {
            ROOTS
                .iter()
                .any(|directory| path.starts_with(&format!("{directory}/")))
        })
        .collect::<Vec<_>>();
    // git lists a symlink without following it, so a linked file or directory
    // could supply sources that are never hashed. Refuse every one under ROOTS,
    // as the earlier directory walk did.
    for path in &listed {
        reject_symlinks(root, path)?;
    }
    let mut paths = listed
        .into_iter()
        .filter(|path| path.ends_with(".lean"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn reject_symlinks(root: &Path, path: &str) -> Result<(), String> {
    let mut current = root.to_path_buf();
    for component in Path::new(path).components() {
        current.push(component);
        let metadata = fs::symlink_metadata(&current)
            .map_err(|error| format!("{}: {error}", current.display()))?;
        require(
            !metadata.file_type().is_symlink(),
            &format!("S6 source inventory rejects symlink {path}"),
        )?;
    }
    Ok(())
}

pub(super) fn hashes(root: &Path) -> Result<Json, String> {
    let mut paths = vec!["validator-s6/check_source.py".to_owned()];
    paths.extend(lean_sources(root)?);
    paths.extend(files(root, "showcase/lexer/fragment", "lsr")?);
    let toolchain = read(root, "validator-s6final/lean-toolchain")?;
    for package in PACKAGES {
        for name in ["lean-toolchain", "lakefile.toml", "lake-manifest.json"] {
            let path = format!("{package}/{name}");
            if name == "lean-toolchain" {
                require(
                    read(root, &path)? == toolchain,
                    &format!("{path} differs from S6 final package toolchain"),
                )?;
            }
            paths.push(path);
        }
    }
    paths.sort();
    paths.dedup();
    let mut result = Json::object();
    for path in paths {
        result.set(&path, sha256_hex(&read(root, &path)?));
    }
    Ok(result)
}

pub(super) fn validate(root: &Path, receipt: &Json) -> Result<(), String> {
    super::unique_keys(receipt)?;
    require(
        string(receipt, "format")? == "laser-s6-audit-receipt-v1",
        "unknown S6 receipt format",
    )?;
    require(
        receipt.get("sha256") == Some(&hashes(root)?),
        "S6 receipt source hashes or source inventory changed; review and run --refresh",
    )?;
    let statements = array(receipt, "statements")?;
    let reports = array(receipt, "axiomReports")?;
    require(
        statements.len() == NAMES.len() && reports.len() == NAMES.len(),
        "S6 receipt must bind the generic theorem and all twelve instantiations",
    )?;
    for (index, name) in NAMES.iter().enumerate() {
        require(
            statements[index]
                .as_str()
                .is_some_and(|s| normalized(s) == statement(index)),
            "S6 receipt differs from the exact canonical statement",
        )?;
        require(
            string(&reports[index], "name")? == *name,
            "S6 axiom report selects a different declaration",
        )?;
        let actual = array(&reports[index], "axioms")?
            .iter()
            .map(Json::as_str)
            .collect::<Vec<_>>();
        require(
            actual
                == [
                    Some("propext"),
                    Some("Classical.choice"),
                    Some("Quot.sound"),
                ],
            "S6 theorem requires exactly the three standard axioms",
        )?;
    }
    require(
        receipt.get("admissions").and_then(Json::as_i64) == Some(0),
        "S6 receipt contains admissions",
    )?;
    for field in ["reachableDeclarations", "ownedDeclarations", "leanSources"] {
        require(
            receipt
                .get(field)
                .and_then(Json::as_i64)
                .is_some_and(|n| n > 0),
            "S6 receipt lacks declaration/source counts",
        )?;
    }
    let source_count = receipt
        .get("sha256")
        .and_then(Json::as_object)
        .unwrap()
        .iter()
        .filter(|(path, _)| path.ends_with(".lean"))
        .count() as i64;
    require(
        receipt.get("leanSources").and_then(Json::as_i64) == Some(source_count),
        "S6 kernel-source count differs from the hashed Lean inventory",
    )?;
    let result = receipt
        .get("sourceSelfTest")
        .ok_or("S6 receipt lacks source self-test")?;
    require(
        string(result, "roundTrips")? == ROUND_TRIPS
            && string(result, "regressions")? == REGRESSIONS,
        "S6 source self-test result differs from the complete expected suite",
    )?;
    Ok(())
}

pub(crate) fn fresh(root: &Path, refresh: bool) -> Result<(), String> {
    let before = hashes(root)?;
    lean_package(
        root,
        PACKAGE,
        "s6",
        &["--no-cache", "build", "S6Final.Axioms"],
    )?;
    let audit = lean_package(
        root,
        PACKAGE,
        "s6",
        &["env", "lean", "-M", "30000", "S6Final/Axioms.lean"],
    )?;
    let mut script =
        "import S6Final.Axioms\nset_option pp.fullNames true\nset_option format.width 1000\n"
            .to_owned();
    for (index, name) in NAMES.iter().enumerate() {
        writeln!(script, "#eval IO.println \"S6_STATEMENT_{index}_BEGIN\"\n#check @{name}\n#eval IO.println \"S6_STATEMENT_{index}_END\"\n#print axioms {name}").unwrap();
    }
    let script = crate::audit_check::Temporary::create(&script)?;
    let output = lean_package(
        root,
        PACKAGE,
        "s6",
        &[
            "env",
            "lean",
            "-M",
            "30000",
            script.0.to_str().ok_or("temporary path is not UTF-8")?,
        ],
    )?;
    eprintln!("laser audit: S6 source binding and --self-test (serial, 38 GB guard)");
    let source = source_self_test(root)?;
    for expected in [ROUND_TRIPS, REGRESSIONS] {
        require(
            source.lines().filter(|line| *line == expected).count() == 1,
            &format!("S6 self-test lacks exactly one {expected} result"),
        )?;
    }
    require(hashes(root)? == before, "S6 inputs changed while checking")?;
    let mut receipt = Json::object();
    receipt.set("format", "laser-s6-audit-receipt-v1");
    receipt.set("sha256", before);
    receipt.set(
        "statements",
        Json::Array(
            NAMES
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    between(
                        &output,
                        &format!("S6_STATEMENT_{index}_BEGIN"),
                        &format!("S6_STATEMENT_{index}_END"),
                    )
                    .map(Json::from)
                })
                .collect::<Result<_, _>>()?,
        ),
    );
    receipt.set(
        "axiomReports",
        Json::Array(
            NAMES
                .iter()
                .map(|name| axioms(&output, name))
                .collect::<Result<_, _>>()?,
        ),
    );
    for (field, prefix) in [
        ("admissions", "Exact admission audit: "),
        ("reachableDeclarations", "Implementation audit: "),
        ("ownedDeclarations", "Owned module audit: "),
        ("leanSources", "Kernel-source audit: "),
    ] {
        receipt.set(field, count(&audit, prefix)?);
    }
    let mut source = Json::object();
    source.set("roundTrips", ROUND_TRIPS);
    source.set("regressions", REGRESSIONS);
    receipt.set("sourceSelfTest", source);
    validate(root, &receipt)?;
    if refresh {
        receipt.set(
            "capturedUtc",
            super::process(root, "date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"])?,
        );
        let path = root.join(RECEIPT);
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&path, format!("{}\n", receipt.to_string_compact()))
            .map_err(|e| e.to_string())?;
        eprintln!("laser audit: recorded {RECEIPT}");
    } else {
        let old = json(root, RECEIPT)?;
        receipt.set("capturedUtc", string(&old, "capturedUtc")?);
        require(
            old == receipt,
            "fresh S6 results differ from receipt; review changes, then use --refresh",
        )?;
    }
    Ok(())
}

pub(super) fn standalone_report(root: &Path, fresh: bool) -> Result<String, String> {
    let receipt = json(root, RECEIPT)?;
    validate(root, &receipt)?;
    let mut text = String::from("Laser S6 source-to-image audit\n");
    for (statement, report) in array(&receipt, "statements")?
        .iter()
        .zip(array(&receipt, "axiomReports")?)
    {
        writeln!(
            text,
            "[receipt] {}\n  #print axioms {}: [propext, Classical.choice, Quot.sound]",
            statement.as_str().unwrap(),
            string(report, "name")?
        )
        .unwrap();
    }
    writeln!(text, "[receipt] zero admissions; {} reachable declarations; {} owned declarations; {} Lean sources.", receipt.get("reachableDeclarations").unwrap().to_string_compact(), receipt.get("ownedDeclarations").unwrap().to_string_compact(), receipt.get("leanSources").unwrap().to_string_compact()).unwrap();
    writeln!(text, "[receipt] {ROUND_TRIPS}; {REGRESSIONS}.").unwrap();
    writeln!(text, "[receipt] captured {}; {}. Bounded image replay and S6 full-closure replay are not part of this command.", string(&receipt, "capturedUtc")?, if fresh { "fresh check passed now" } else { "Lean not rerun; use --check" }).unwrap();
    file_line(root, RECEIPT, &mut text)?;
    Ok(text.trim_end().into())
}

pub(super) fn report(
    root: &Path,
    image: &Image,
    fresh: bool,
    text: &mut String,
) -> Result<(), String> {
    let receipt = json(root, RECEIPT)?;
    validate(root, &receipt)?;
    writeln!(text, "6. Laser source binding and fragment surface meaning: the front end is no longer trusted for this bound fragment.").unwrap();
    writeln!(text, "  Source completion from a faithful initial state and the image's same observation follow from S6.source_refines; no front-end or source-completion premise remains.").unwrap();
    let selected = format!("S6Final.{}_source_refines", image.name);
    for name in [NAMES[0], selected.as_str()] {
        let index = NAMES
            .iter()
            .position(|n| *n == name)
            .ok_or("missing S6 image instantiation")?;
        writeln!(
            text,
            "  [receipt] {}",
            array(&receipt, "statements")?[index].as_str().unwrap()
        )
        .unwrap();
        writeln!(
            text,
            "  [receipt] #print axioms {name}\n    [propext, Classical.choice, Quot.sound]"
        )
        .unwrap();
    }
    writeln!(text, "  [receipt] S6Final.Axioms: zero admissions; {} reachable declarations; {} owned declarations; {} Lean sources.",
        receipt.get("reachableDeclarations").unwrap().to_string_compact(),
        receipt.get("ownedDeclarations").unwrap().to_string_compact(),
        receipt.get("leanSources").unwrap().to_string_compact()).unwrap();
    writeln!(
        text,
        "  [receipt] Source binding --self-test: {ROUND_TRIPS}; {REGRESSIONS}."
    )
    .unwrap();
    writeln!(text, "  [receipt] S6 captured {}; {}. This is elaboration/admission evidence; S6 full-closure kernel replay is not claimed.",
        string(&receipt, "capturedUtc")?, if fresh { "fresh check passed now" } else { "Lean and source self-test not rerun; use --check" }).unwrap();
    writeln!(text, "  [now] S6 receipt and complete Lean/configuration/source-package inventory hashes match current bytes:").unwrap();
    file_line(root, RECEIPT, text)?;
    for path in [
        "validator-s6/S6/Final.lean",
        "validator-s6final/S6Final/Headlines.lean",
        "validator-s6final/S6Final/StatementPins.lean",
        "validator-s6final/S6Final/Axioms.lean",
    ] {
        file_line(root, path, text)?;
    }
    writeln!(
        text,
        "  [now] Trusted source meaning, joint boundary, root entry and observation definitions:"
    )
    .unwrap();
    for path in MEANING {
        file_line(root, path, text)?;
    }
    writeln!(text, "  [now] Trusted entry inputs include Simple.tokenBuffer (TokenStores.lean) and savedBase (Contracts.lean).").unwrap();
    writeln!(text, "  [now] Trusted joint predicates include Inputs and FrameReady (LexerLeaf/Contracts.lean), Checked (FragmentV1Rules/Paths.lean), Segment (FragmentV1Hoare.lean) and Steps (FragmentV1Lemmas.lean).").unwrap();
    writeln!(
        text,
        "  [now] Trusted source binding/export and build inputs:"
    )
    .unwrap();
    for path in [
        "validator-s6/SourceValues.lean",
        "validator-s6/check_source.py",
    ] {
        file_line(root, path, text)?;
    }
    for package in ["validator-s6", PACKAGE] {
        for name in ["lean-toolchain", "lakefile.toml", "lake-manifest.json"] {
            file_line(root, &format!("{package}/{name}"), text)?;
        }
    }
    writeln!(
        text,
        "  [now] Complete .lsr package inventory (including auxiliary declarations/import checks):"
    )
    .unwrap();
    for path in files(root, "showcase/lexer/fragment", "lsr")? {
        file_line(root, &path, text)?;
    }
    writeln!(text, "  The surface syntax, arithmetic, permissions, control flow, declarations, literal-kind reconstruction and entry/observation definitions are trusted to express intended Laser meaning. Lean checks the proofs. The independent checker binds the exported terms to source bytes under its lexical normalization. Its filesystem I/O, Python 3 runtime/standard library and Lean export execution remain outside the kernel theorem. This covers the bound closed lexer fragment; arbitrary Laser programs and the Rust producer are not verified.").unwrap();
    Ok(())
}
