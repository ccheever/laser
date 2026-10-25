use super::*;

fn case(name: &str) -> Case {
    Case {
        directed: false,
        name: name.into(),
        input: "x".into(),
        output: LexOut {
            ntok: 1,
            nref: 0,
            consumed: 1,
        },
        tokens: vec![Token {
            start: 0,
            end: 1,
            line: 1,
            col_kind: 1,
        }],
        refusals: vec![],
    }
}
fn comparisons(cases: &[Case], actual: &[Json]) -> (usize, usize, usize) {
    compare(
        cases,
        actual,
        &BTreeMap::new(),
        &mut Output::new(&mut vec![], false),
        "test",
    )
    .unwrap()
}

#[test]
fn same_observation_ignores_object_key_order_but_no_fields() {
    let a = Json::parse(r#"{"index":0,"status":"ok"}"#).unwrap();
    let b = Json::parse(r#"{"status":"ok","index":0}"#).unwrap();
    assert!(same_observation(&a, &b));
    for text in [
        r#"{"index":0}"#,
        r#"{"index":0,"status":"ok","extra":0}"#,
        "[]",
    ] {
        assert!(!same_observation(&a, &Json::parse(text).unwrap()));
    }
}
#[test]
fn compare_checks_each_count_and_output_prefix() {
    let c = [case("port")];
    let exact = observation(0, &c[0]);
    assert_eq!(comparisons(&c, &[exact.clone()]), (1, 0, 0));
    for key in ["ntok", "nref", "consumed"] {
        let mut changed = exact.clone();
        changed.set(key, 99usize);
        assert_eq!(comparisons(&c, &[changed]), (0, 1, 0));
    }
    for key in ["tokens", "refusals"] {
        let mut changed = exact.clone();
        changed.set(key, Json::Array(vec![Json::from(99i64)]));
        assert_eq!(comparisons(&c, &[changed]), (0, 1, 0));
    }
}
#[test]
fn compare_aggregates_all_calls_in_one_identity() {
    let c = [case("benchmark"), case("benchmark")];
    let mut bad = observation(1, &c[1]);
    bad.set("consumed", 0usize);
    assert_eq!(comparisons(&c, &[observation(0, &c[0]), bad]), (0, 1, 0));
}
#[test]
fn compare_duplicate_missing_and_unknown_observations_fail_closed() {
    let c = [case("a"), case("b")];
    let a = observation(0, &c[0]);
    assert_eq!(comparisons(&c, &[a.clone(), a]), (0, 0, 2));
    let mut unknown = observation(1, &c[1]);
    unknown.set("status", "unknown");
    assert_eq!(
        comparisons(&c, &[observation(0, &c[0]), unknown]),
        (1, 0, 1)
    );
    assert!(
        compare(
            &c,
            &[],
            &BTreeMap::new(),
            &mut Output::new(&mut vec![], false),
            "test"
        )
        .is_err()
    );
    let extra = [
        observation(0, &c[0]),
        observation(1, &c[1]),
        observation(2, &c[1]),
    ];
    assert!(
        compare(
            &c,
            &extra,
            &BTreeMap::new(),
            &mut Output::new(&mut vec![], false),
            "test"
        )
        .is_err()
    );
}
#[test]
fn compare_checks_refusal_records_and_keeps_counts_visible() {
    let mut c = case("refusal");
    c.output.nref = 1;
    c.tokens.clear();
    c.refusals.push(Refusal {
        id: 7,
        line: 1,
        col: 1,
    });
    let mut bad = observation(0, &c);
    bad.set("refusals", Json::Array(vec![]));
    assert_eq!(comparisons(&[c], &[bad]), (0, 1, 0));
}
#[test]
fn compare_reports_golden_projection_mismatch() {
    let c = [case("golden")];
    let dir = fresh_directory().unwrap();
    let path = dir.join("case.exact");
    fs::write(path.with_extension("jsonl"), "wrong\n").unwrap();
    let goldens = BTreeMap::from([("golden".into(), path)]);
    assert_eq!(
        compare(
            &c,
            &[observation(0, &c[0])],
            &goldens,
            &mut Output::new(&mut vec![], false),
            "test"
        )
        .unwrap(),
        (0, 1, 0)
    );
    fs::remove_dir_all(dir).unwrap();
}
