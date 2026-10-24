use super::*;

#[test]
fn reviewer_round2_programs_have_expected_verdicts() {
    test_prelude();
    let root = project().join(format!(".generated/verify-round2-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for (name, status, equal, divergent, unknown) in [
        ("f1_nan_sign.lsr", "divergent", 0, 1, 0),
        ("f1_control.lsr", "divergent", 0, 1, 0),
        ("a1.lsr", "divergent", 0, 2, 0),
        ("a2.lsr", "equal", 10, 0, 0),
        ("a3.lsr", "equal", 4, 0, 0),
        ("a4.lsr", "unknown", 7, 0, 1),
        ("a5.lsr", "equal", 4, 0, 0),
        ("a6.lsr", "unknown", 0, 0, 4),
        ("h1.lsr", "equal", 24, 0, 0),
        ("c1/c1.lsr", "equal", 2, 0, 0),
        ("c2/c2.lsr", "equal", 1, 0, 0),
        ("c3/c3.lsr", "equal", 1, 0, 0),
        ("c4/c4.lsr", "equal", 1, 0, 0),
        ("c6/c6.lsr", "equal", 1, 0, 0),
        ("p1", "equal", 1, 0, 0),
        ("p3", "equal", 2, 0, 0),
        ("evidence.lsr", "equal", 10, 0, 0),
        ("contracts.lsr", "equal", 2, 0, 0),
        ("performed.lsr", "equal", 1, 0, 0),
    ] {
        let path = project().join("corpus/verify_round2").join(name);
        let c = load(path.to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0, "{name}");
        let text = lean_emit::emit(&c.files, c.tables.as_ref().unwrap(), "round2").unwrap();
        let pilot = crate::test_support::reports(&c, None, None);
        let result = compare(
            &c,
            &text,
            &pilot,
            &root.join(format!("{}.lean", name.replace(['.', '/'], "_"))),
        )
        .unwrap();
        assert_eq!(
            result.get("status").and_then(Json::as_str),
            Some(status),
            "{name}: {result:?}"
        );
        for (key, expected) in [
            ("equal", equal),
            ("divergent", divergent),
            ("unknown", unknown),
        ] {
            assert_eq!(
                result.get(key).and_then(Json::as_i64),
                Some(expected),
                "{name}: {result:?}"
            );
        }
    }
    // Supplied negative controls remain checker refusals, not equal packages.
    for name in ["c5/c5.lsr", "p2"] {
        let c = load(
            project()
                .join("corpus/verify_round2")
                .join(name)
                .to_str()
                .unwrap(),
        )
        .unwrap();
        assert!(c.errors() > 0, "{name}");
    }
}

#[test]
fn round2_evidence_distinguishes_boolean_paths_and_predicate_operands() {
    let c = load(
        project()
            .join("corpus/verify_round2/evidence.lsr")
            .to_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(c.errors(), 0);
    let reports = crate::test_support::reports(&c, None, None);
    let observations = reports
        .iter()
        .map(|p| portable(&c, p).unwrap())
        .collect::<Vec<_>>();
    for (i, expected) in [
        (0, Some(0)),
        (1, Some(1)),
        (2, Some(1)),
        (3, Some(2)),
        (4, None),
    ] {
        assert_eq!(
            observations[i].get("conjunct").and_then(Json::as_i64),
            expected
        );
    }
    for i in [5, 6, 7] {
        assert_eq!(
            observations[i]
                .get("values")
                .and_then(Json::as_array)
                .unwrap()
                .len(),
            2
        );
        assert_ne!(observations[i].get("assertion"), Some(&Json::Null));
    }
    assert_eq!(
        observations[8].get("conjuncts"),
        Some(&Json::parse("[0,3]").unwrap())
    );
    assert_eq!(
        observations[9].get("conjuncts"),
        Some(&Json::parse("[1,3]").unwrap())
    );
    assert_eq!(
        observations[8].get("conjunct"),
        observations[9].get("conjunct")
    );
    let mut changed_path = observations[8].clone();
    changed_path.set(
        "conjuncts",
        observations[9].get("conjuncts").unwrap().clone(),
    );
    assert_eq!(
        compare_observations(
            "fixture",
            &[observations[8].clone()],
            &[changed_path],
            Path::new("Model.lean")
        )
        .get("status")
        .and_then(Json::as_str),
        Some("divergent")
    );
    let mut other = observations[0].clone();
    other.set("conjunct", 1usize);
    assert_eq!(
        compare_observations(
            "fixture",
            &[observations[0].clone()],
            &[other],
            Path::new("Model.lean")
        )
        .get("status")
        .and_then(Json::as_str),
        Some("divergent")
    );
}

#[test]
fn round2_proof_profiles_block_properties_and_label_replay_coverage() {
    test_prelude();
    for name in ["p1", "p3", "c6/c6.lsr", "contracts.lsr"] {
        let path = project().join("corpus/verify_round2").join(name);
        let mut bytes = Vec::new();
        crate::prove::execute(path.to_str().unwrap(), &mut Output::new(&mut bytes, false)).unwrap();
        let records = String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|s| Json::parse(s).unwrap())
            .collect::<Vec<_>>();
        let goal = records
            .iter()
            .find(|r| {
                r.get("obligation").and_then(Json::as_str)
                    == Some(if name.starts_with('p') {
                        "property"
                    } else {
                        "test-case"
                    })
            })
            .unwrap();
        let coverage = goal.get("coverage").unwrap();
        if name.starts_with('p') {
            assert_eq!(
                goal.get("status").and_then(Json::as_str),
                Some("unsupported")
            );
            assert_eq!(
                coverage.get("status").and_then(Json::as_str),
                Some("uncovered")
            );
            assert_eq!(
                coverage.get("basis").and_then(Json::as_str),
                Some("goal-dependencies")
            );
            assert!(
                coverage
                    .get("unexecuted_functions")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|f| f.as_str() == Some("never")),
                "{goal:?}"
            );
        } else {
            assert_eq!(
                goal.get("status").and_then(Json::as_str),
                Some("counterexample")
            );
            assert_eq!(
                coverage.get("status").and_then(Json::as_str),
                Some("covered-by-replay")
            );
        }
    }
}
