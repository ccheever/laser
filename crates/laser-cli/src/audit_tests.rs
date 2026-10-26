use super::*;

#[test]
fn s4v2_and_s3_audits_run_against_current_tree() {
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
            "Lean not rerun; use --check".into(), "Laser front end is trusted until S6".into(),
            "Loader: macOS dyld".into(), "Linux kernel ELF loader".into(),
            "Not trusted: compiler, allocator, encoder, writer, C compiler, LLVM, rustc, assembler, linker.".into(),
            "recorded deployment evidence, not a proof".into(),
        ] { assert!(text.contains(&expected), "missing {expected}\n{text}"); }
    }
}

#[test]
fn rejects_stale_receipts_and_nonstandard_axioms() {
    let root = repository_root().unwrap();
    let image = Image::select("s4v2").unwrap();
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
    changed = receipt;
    changed.set("headline", "S4V2R.V2.lexer_shape_recipe_refines_of_rows");
    assert!(validate_receipt(&root, &image, &changed, &literal).is_err());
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
