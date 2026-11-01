use super::*;

#[test]
fn selected_audits_run_against_current_tree() {
    for (image, theorem, count, digest) in [
        (
            "s4v2",
            "S4V2R.V2.lexer_shape_recipe_refines",
            8324,
            "f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf",
        ),
        (
            "s3",
            "Validator.S3.lexer_encoded_refines",
            17785,
            "af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9",
        ),
        (
            "inline",
            "SInline.lexer_inline_recipe_refines",
            9045,
            "891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c",
        ),
        (
            "promote",
            "SPromote.lexer_promoted_refines",
            9063,
            "a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a",
        ),
        (
            "clean",
            "SClean.lexer_clean_refines",
            6105,
            "99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c",
        ),
        (
            "tune",
            "STune.lexer_tuned_refines",
            6105,
            "1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b",
        ),
        (
            "shape",
            "SShape.lexer_shaped_refines",
            6105,
            "19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480",
        ),
        (
            "dscan",
            "SDscan.Split.Bridge.lexer_dscan_refines",
            6105,
            "15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806",
        ),
        (
            "layout",
            "Layout.Dscan.lexer_layout_dscan_refines",
            5948,
            "90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b",
        ),
    ] {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = crate::run_with_io(
            &["audit".into(), image.into(), "--human".into()],
            &mut std::io::Cursor::new([]),
            &mut stdout,
            &mut stderr,
        );
        let text = String::from_utf8(stdout).unwrap();
        assert_eq!(code, 0, "{text}\n{}", String::from_utf8_lossy(&stderr));
        for expected in [
            format!("Laser proved lexer audit: {image}"),
            format!("#print axioms {theorem}\n  [propext, Classical.choice, Quot.sound]"),
            format!("{count} words; {} bytes; LE image sha256={digest}", count * 4),
            "zero admissions;".into(), "reachable declarations;".into(), "owned declarations;".into(),
            "Lean not rerun; use --check".into(), "the front end is no longer trusted for this bound fragment".into(),
            format!("S6Final.{image}_source_refines : S6.Root.SourceRefines"),
            "#print axioms S6.source_refines".into(),
            "Front-end files — not trusted for this bound fragment".into(),
            "Trusted entry inputs include Simple.tokenBuffer".into(),
            "savedBase (Contracts.lean)".into(),
            "Trusted joint predicates include Inputs and FrameReady".into(),
            "validator/Validator/Showcase/FragmentV1Rules/Paths.lean sha256=".into(),
            "validator/Validator/Showcase/FragmentV1Lemmas.lean sha256=".into(),
            "validator-s6/S6/Joint.lean sha256=".into(),
            "validator-s6/S6/LexSpans/Entry.lean sha256=".into(),
            "validator-s6/SourceValues.lean sha256=".into(),
            "validator-s6/check_source.py sha256=".into(),
            "Complete .lsr package inventory".into(),
            "104/104 normalization and mutation regressions passed".into(),
            "Loader: macOS deployment trusts dyld".into(),
            "Linux kernel's ELF loader and static musl startup (rcrt1 / __dls2)".into(),
            "Each loader/startup is trusted only for its deployment".into(),
            format!("{}/lean-toolchain sha256=", Image::select(image).unwrap().package),
            "Every lean-toolchain in the receipt source set is byte-identical".into(),
            "[recorded] Entry-contract summary:".into(),
            "[recorded] Layout summary:".into(),
            "showcase/lexer/arm-d/src/elf_extractor.rs sha256=".into(),
            LINUX_VM_RECORD.into(),
            "Linux hardware conformance of the ISA semantics is not recorded".into(),
            "u64 big-endian path byte length".into(),
            "encountered symlinks and non-UTF-8 paths fail".into(),
            "Not trusted: compiler, allocator, encoder, writer, C compiler, LLVM, rustc, assembler, linker.".into(),
            "recorded deployment evidence, not a proof".into(),
        ] { assert!(text.contains(&expected), "missing {expected}\n{text}"); }
    }
}

#[test]
fn tampered_s6_receipt_is_rejected() {
    let root = repository_root().unwrap();
    let receipt = json(&root, s6::RECEIPT).unwrap();
    s6::validate(&root, &receipt).unwrap();
    for field in [
        "admissions",
        "leanSources",
        "statements",
        "axiomReports",
        "sourceSelfTest",
        "sha256",
    ] {
        let mut changed = receipt.clone();
        changed.set(
            field,
            if matches!(field, "admissions" | "leanSources") {
                Json::from(1i64)
            } else {
                Json::Array(vec![])
            },
        );
        assert!(
            s6::validate(&root, &changed).is_err(),
            "accepted tampered S6 {field}"
        );
    }
    let mut statements = array(&receipt, "statements").unwrap().to_vec();
    statements[1] = Json::from(format!("{} -> True", statements[1].as_str().unwrap()));
    let mut changed = receipt.clone();
    changed.set("statements", Json::Array(statements));
    assert!(
        s6::validate(&root, &changed)
            .unwrap_err()
            .contains("canonical statement")
    );
    let generic = array(&receipt, "statements").unwrap()[0].as_str().unwrap();
    for mutation in [
        generic.replace("lexerS3", "LaserFragment.program"),
        generic.replace("→ S6.Root.SourceRefines", "→ True → S6.Root.SourceRefines"),
        generic.replace(
            "∀ (image : Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact),",
            "",
        ),
    ] {
        let mut statements = array(&receipt, "statements").unwrap().to_vec();
        statements[0] = Json::from(mutation);
        changed = receipt.clone();
        changed.set("statements", Json::Array(statements));
        assert!(
            s6::validate(&root, &changed)
                .unwrap_err()
                .contains("canonical statement")
        );
    }
    let mut hashes = receipt.get("sha256").unwrap().clone();
    hashes.set("validator-s6/check_source.py", "0".repeat(64));
    changed = receipt.clone();
    changed.set("sha256", hashes);
    assert!(
        s6::validate(&root, &changed)
            .unwrap_err()
            .contains("source hashes")
    );
    let mut result = receipt.get("sourceSelfTest").unwrap().clone();
    result.set(
        "regressions",
        "0/0 normalization and mutation regressions passed",
    );
    changed = receipt.clone();
    changed.set("sourceSelfTest", result);
    assert!(
        s6::validate(&root, &changed)
            .unwrap_err()
            .contains("self-test result")
    );
    let mut reports = array(&receipt, "axiomReports").unwrap().to_vec();
    reports[0].set("axioms", Json::Array(vec![Json::from("sorryAx")]));
    changed = receipt.clone();
    changed.set("axiomReports", Json::Array(reports));
    assert!(
        s6::validate(&root, &changed)
            .unwrap_err()
            .contains("standard axioms")
    );
    changed = receipt;
    let Json::Object(entries) = &mut changed else {
        panic!("expected S6 receipt object")
    };
    entries.push(("admissions".into(), Json::from(1i64)));
    assert!(
        s6::validate(&root, &changed)
            .unwrap_err()
            .contains("duplicate JSON field")
    );
}

struct TestDirectory(PathBuf);
impl TestDirectory {
    fn new() -> Self {
        // Parallel tests can read the same clock value; the counter keeps
        // names unique within the process.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "laser-audit-test-{}-{serial}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
}
impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn duplicate_keys_cannot_hide_admissions_or_axioms_in_a_valid_receipt() {
    let root = repository_root().unwrap();
    let image = Image::select("s4v2").unwrap();
    let receipt = json(&root, &format!("{}/audit-receipt.json", image.directory())).unwrap();
    let literal = read(
        &root,
        &format!("{}/literal-receipt.json", image.directory()),
    )
    .unwrap();
    validate_receipt(&root, &image, &receipt, &literal).unwrap();

    let mut changed = receipt.clone();
    let Json::Object(entries) = &mut changed else {
        panic!("expected receipt object")
    };
    entries.push(("admissions".into(), Json::from(1i64)));
    let error = validate_receipt(&root, &image, &changed, &literal).unwrap_err();
    assert!(
        error.contains("duplicate JSON field \"admissions\""),
        "{error}"
    );

    let mut reports = array(&receipt, "axiomReports").unwrap().to_vec();
    let Json::Object(entries) = &mut reports[0] else {
        panic!("expected axiom report object")
    };
    entries.push(("axioms".into(), Json::Array(vec![Json::from("sorryAx")])));
    changed = receipt;
    changed.set("axiomReports", Json::Array(reports));
    let error = validate_receipt(&root, &image, &changed, &literal).unwrap_err();
    assert!(error.contains("duplicate JSON field \"axioms\""), "{error}");
}

#[test]
fn audit_and_literal_json_readers_reject_duplicates_in_every_object() {
    let directory = TestDirectory::new();
    for path in ["audit-receipt.json", "literal-receipt.json"] {
        for text in [
            r#"{"admissions":0,"admissions":1}"#,
            r#"{"admissions":0,"\u0061dmissions":1}"#,
            r#"{"sha256":{"path":"first","path":"last"}}"#,
            r#"{"axiomReports":[{"name":"T","axioms":[],"axioms":["sorryAx"]}]}"#,
            r#"{"unconsumed":[{"deep":{"key":1,"key":2}}]}"#,
        ] {
            directory.write(path, text);
            let error = json(&directory.0, path).unwrap_err();
            assert!(
                error.contains("duplicate JSON field"),
                "{path}: {text}: {error}"
            );
        }
        directory.write(path, r#"{"left":{"key":1},"right":{"key":2}}"#);
        json(&directory.0, path).unwrap();
    }
}

#[test]
fn length_prefixed_tree_entries_distinguish_filename_content_collisions() {
    let digest = |path, bytes: &[u8]| {
        let mut hash = Sha256::new();
        hash_tree_entry(&mut hash, path, bytes);
        hash.finish_hex()
    };
    assert_ne!(digest("a", b"b:1\nX"), digest("a:6\nb", b"X"));
    // Five content bytes make the old filename:size\n encoding collide exactly.
    assert_eq!(format!("a:{}\nb:1\nX", b"b:1\nX".len()), "a:5\nb:1\nX");
    assert_ne!(digest("a", b"b:1\nX"), digest("a:5\nb", b"X"));

    // Exercise the actual walker/printer too, using matching .rs extensions.
    let directory = TestDirectory::new();
    directory.write("left/a.rs", b"b.rs:1\nX");
    directory.write("right/a.rs:8\nb.rs", b"X");
    let mut left = String::new();
    let mut right = String::new();
    tree_line(&directory.0, "left", "rs", &mut left).unwrap();
    tree_line(&directory.0, "right", "rs", &mut right).unwrap();
    assert_ne!(
        left.split_once("root-sha256=").unwrap().1,
        right.split_once("root-sha256=").unwrap().1
    );
}

#[cfg(unix)]
#[test]
fn directory_hash_rejects_file_directory_and_root_symlinks() {
    use std::os::unix::fs::symlink;
    let directory = TestDirectory::new();
    directory.write("outside/file.rs", b"source");
    fs::create_dir(directory.0.join("src")).unwrap();
    for (name, target) in [
        ("link.rs", "../outside/file.rs"),
        ("linked-dir", "../outside"),
        ("dangling.rs", "../absent"),
        (".hidden", "../outside"),
        ("raw", "../outside"),
        ("target", "../outside"),
    ] {
        let link = directory.0.join("src").join(name);
        symlink(target, &link).unwrap();
        let error = tree_line(&directory.0, "src", "rs", &mut String::new()).unwrap_err();
        assert!(error.contains("rejects symlink"), "{name}: {error}");
        fs::remove_file(link).unwrap();
    }
    symlink("src", directory.0.join("root-link")).unwrap();
    let error = tree_line(&directory.0, "root-link", "rs", &mut String::new()).unwrap_err();
    assert!(error.contains("rejects symlink"), "{error}");
}

#[cfg(unix)]
#[test]
fn directory_hash_path_encoding_rejects_non_utf8() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let path = PathBuf::from(OsString::from_vec(b"bad-\xff.rs".to_vec()));
    let error = utf8_path(&path).unwrap_err();
    assert!(error.contains("requires UTF-8 paths"), "{error}");
}

#[test]
fn toolchains_must_match_the_selected_package_byte_for_byte() {
    let directory = TestDirectory::new();
    let image = Image::select("s4v2").unwrap();
    let selected = "validator-s4v2r/lean-toolchain";
    let dependency = "validator/lean-toolchain";
    let pin = b"leanprover/lean4:v4.34.1\n";
    directory.write(selected, pin);
    directory.write(dependency, pin);
    let mut hashes = Json::object();
    hashes.set(selected, sha256_hex(pin));
    hashes.set(dependency, sha256_hex(pin));
    let mut receipt = Json::object();
    receipt.set("sha256", hashes.clone());
    assert_eq!(
        check_toolchains(&directory.0, &image, &receipt).unwrap(),
        pin
    );

    // Both hashes match current bytes; the cross-package disagreement must fail.
    let changed_pin = b"leanprover/lean4:v4.34.1";
    directory.write(dependency, changed_pin);
    hashes.set(dependency, sha256_hex(changed_pin));
    receipt.set("sha256", hashes.clone());
    let error = check_toolchains(&directory.0, &image, &receipt).unwrap_err();
    assert!(
        error.contains(&format!(
            "{dependency} differs from selected package toolchain {selected}"
        )),
        "{error}"
    );
    directory.write(
        &format!("{}/literal-receipt.json", image.directory()),
        receipt.to_string_compact(),
    );
    // Both modes must reject this before attempting any Lake/Lean command.
    for refresh in [false, true] {
        let error = crate::audit_check::fresh(&directory.0, &image, refresh).unwrap_err();
        assert!(
            error.contains("differs from selected package toolchain"),
            "{error}"
        );
    }
    directory.write(selected, changed_pin);
    hashes.set(selected, sha256_hex(changed_pin));
    receipt.set("sha256", hashes);
    assert_eq!(
        check_toolchains(&directory.0, &image, &receipt).unwrap(),
        changed_pin
    );

    let mut hashes = Json::object();
    hashes.set(dependency, sha256_hex(changed_pin));
    receipt.set("sha256", hashes);
    let error = check_toolchains(&directory.0, &image, &receipt).unwrap_err();
    assert!(
        error.contains("lacks selected package toolchain"),
        "{error}"
    );
}

#[test]
fn rejects_stale_receipts_and_nonstandard_axioms() {
    for (name, conditional) in [
        ("s4v2", "S4V2R.V2.lexer_shape_recipe_refines_of_rows"),
        ("dscan", "SDscan.Split.lexer_dscan_refines_of_rows"),
        ("layout", "Layout.Dscan.lexer_layout_refines_of_instance"),
    ] {
        let root = repository_root().unwrap();
        let image = Image::select(name).unwrap();
        let path = format!("{}/audit-receipt.json", image.directory());
        let receipt = json(&root, &path).unwrap();
        let literal = read(
            &root,
            &format!("{}/literal-receipt.json", image.directory()),
        )
        .unwrap();
        validate_receipt(&root, &image, &receipt, &literal).unwrap();
        assert!(validate_receipt(&root, &image, &receipt, b"changed receipt").is_err());
        let mut changed = receipt.clone();
        changed.set("admissions", 1i64);
        assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
        let mut reports = array(&receipt, "axiomReports").unwrap().to_vec();
        reports[0].set("axioms", Json::Array(vec![Json::from("sorryAx")]));
        changed = receipt.clone();
        changed.set("axiomReports", Json::Array(reports));
        assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
        changed = receipt.clone();
        changed.set(
            "statement",
            format!("{} -> True", string(&receipt, "statement").unwrap()),
        );
        assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
        if name == "layout" {
            // @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — receipt text must retain the original literal candidate and universal axiom report.
            changed = receipt.clone();
            changed.set("statement", "Layout.Dscan.lexer_layout_dscan_refines : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 Layout.Dscan.layoutImage.toArtifact");
            assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
            let mut reports = array(&receipt, "axiomReports").unwrap().to_vec();
            assert_eq!(
                string(reports.last().unwrap(), "name").unwrap(),
                "Layout.Dscan.headline"
            );
            reports.pop();
            changed = receipt.clone();
            changed.set("axiomReports", Json::Array(reports));
            assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
        }
        changed = receipt;
        changed.set("headline", conditional);
        assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
    }
}

#[test]
fn current_tree_check_rejects_a_changed_source_digest() {
    let root = repository_root().unwrap();
    let mut receipt = json(
        &root,
        "showcase/lexer/arm-d/image/s4v2/literal-receipt.json",
    )
    .unwrap();
    let mut hashes = receipt.get("sha256").unwrap().clone();
    hashes.set("validator/Validator/Arm64/Exec.lean", "0".repeat(64));
    receipt.set("sha256", hashes);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "laser-audit-test-{}-{nonce}.json",
        std::process::id()
    ));
    std::fs::write(&path, receipt.to_string_compact()).unwrap();
    let result = process(
        &root,
        "python3",
        &[
            "-I",
            "showcase/lexer/arm-d/check_literal.py",
            "--image",
            "s4v2",
            "--receipt",
            path.to_str().unwrap(),
        ],
    );
    std::fs::remove_file(path).unwrap();
    let error = result.unwrap_err();
    assert!(
        error.contains("receipt.sha256.validator/Validator/Arm64/Exec.lean"),
        "{error}"
    );
}

#[test]
fn all_twelve_selections_and_s6_instantiations_are_available() {
    let root = repository_root().unwrap();
    let receipt = json(&root, s6::RECEIPT).unwrap();
    let statements = array(&receipt, "statements").unwrap();
    assert_eq!(statements.len(), 13);
    for name in [
        "s3", "s4homes", "s4recipe", "s4lite", "s4v2", "inline", "promote", "clean", "tune",
        "shape", "dscan", "layout",
    ] {
        let image = Image::select(name).unwrap();
        assert_eq!(image.name, name);
        assert!(statements.iter().any(|statement| {
            statement
                .as_str()
                .unwrap()
                .starts_with(&format!("S6Final.{name}_source_refines :"))
        }));
        let receipt = json(&root, &format!("{}/audit-receipt.json", image.directory())).unwrap();
        let literal = read(
            &root,
            &format!("{}/literal-receipt.json", image.directory()),
        )
        .unwrap();
        validate_receipt(&root, &image, &receipt, &literal).unwrap();
        assert!(root.join(image.replay_source()).is_file());
    }
    assert!(Image::select("shaped").is_err());
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = crate::run_with_io(
        &["audit".into(), "s6".into(), "--human".into()],
        &mut std::io::Cursor::new([]),
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
    let text = String::from_utf8(stdout).unwrap();
    assert_eq!(text.matches("#print axioms ").count(), 13);
    assert!(text.contains("104/104 normalization and mutation regressions passed"));
}

#[test]
fn s6_inventory_ignores_scratch_drivers_and_tracks_unignored_sources() {
    let directory = TestDirectory::new();
    process(&directory.0, "git", &["init", "-q"]).unwrap();
    directory.write(".gitignore", "raw/\n.lake/\n");
    directory.write(
        "validator-inline/SInline/TrackedScope.lean",
        "def source := 1\n",
    );
    let before = s6::lean_sources(&directory.0).unwrap();
    assert_eq!(before, ["validator-inline/SInline/TrackedScope.lean"]);
    directory.write(
        "validator-inline/raw/nested/Regenerate.lean",
        "def ignored := 2\n",
    );
    directory.write("validator-inline/.lake/Cache.lean", "def ignored := 3\n");
    assert_eq!(s6::lean_sources(&directory.0).unwrap(), before);
    directory.write("validator-inline/SInline/Added.lean", "def added := 4\n");
    assert_eq!(
        s6::lean_sources(&directory.0).unwrap().len(),
        before.len() + 1
    );
    fs::remove_file(directory.0.join(&before[0])).unwrap();
    assert_eq!(
        s6::lean_sources(&directory.0).unwrap(),
        ["validator-inline/SInline/Added.lean"]
    );
}

#[test]
fn s6_inventory_rejects_symlinked_sources() {
    use std::os::unix::fs::symlink;
    let directory = TestDirectory::new();
    process(&directory.0, "git", &["init", "-q"]).unwrap();
    directory.write("validator-inline/SInline/Real.lean", "def source := 1\n");
    directory.write("outside/Extra.lean", "def extra := 2\n");
    assert!(s6::lean_sources(&directory.0).is_ok());
    for (link, target) in [
        ("validator-inline/SInline/File.lean", "Real.lean"),
        ("validator-inline/SInline/Extra", "../../outside"),
    ] {
        let path = directory.0.join(link);
        symlink(target, &path).unwrap();
        let error = s6::lean_sources(&directory.0).unwrap_err();
        assert!(error.contains("rejects symlink"), "{link}: {error}");
        fs::remove_file(&path).unwrap();
    }
    assert!(s6::lean_sources(&directory.0).is_ok());
}
