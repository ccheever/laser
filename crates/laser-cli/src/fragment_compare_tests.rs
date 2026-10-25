use super::*;

fn case(name: &str) -> Case {
    Case {
        directed: false,
        expected_failure: None,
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

// @ref LLP 0002.003#4-sequence-gates-and-cost — expected failures compare their kind, code and exact site
#[test]
fn expected_failure_checks_kind_code_and_site_and_reports_actual() {
    let expected = Json::parse(r#"{"status":"failure","kind":"annotationFailure","code":"invariant","message":"annotation failed","site":{"file":"range.lsr","line":3,"column":24,"inlineFrames":[]}}"#).unwrap();
    let mut c = case("annotated range");
    c.expected_failure = Some(expected);
    let cases = [c];
    let exact = observation(0, &cases[0]);
    assert_eq!(comparisons(&cases, &[exact.clone()]), (1, 0, 0));
    for (key, value) in [
        ("kind", Json::from("guardFailure")),
        ("code", Json::from("decrease")),
        ("site", Json::Null),
    ] {
        let mut bad = exact.clone();
        bad.set(key, value);
        assert_eq!(comparisons(&cases, &[bad]), (0, 1, 0));
    }
    let mut bytes = vec![];
    assert_eq!(
        compare(
            &[case("unexpected failure")],
            &[exact.clone()],
            &BTreeMap::new(),
            &mut Output::new(&mut bytes, false),
            "test"
        )
        .unwrap(),
        (0, 1, 0)
    );
    let emitted = String::from_utf8(bytes).unwrap();
    assert!(
        emitted.contains("annotationFailure") && emitted.contains("range.lsr"),
        "{emitted}"
    );
}

// @ref LLP 0002.003#4-sequence-gates-and-cost — real printer/Pilot/IR failure parity, opt-in Lean dependency
#[test]
#[ignore = "requires lake and the built FragmentV1Relation module"]
fn producer_failures_match_pilot_sites_and_runner_classifies_outcomes() {
    use std::process::Command;
    let cases = [
        (
            "for i in 0..1 invariant i > 0 decreases 1 - i { assert false }",
            "E_INVARIANT_FAILED",
            "annotationFailure",
            "invariant",
            "annotation failed",
        ),
        (
            "for i in 0..2 invariant i < 2 decreases 0 {}",
            "E_DECREASES_FAILED",
            "annotationFailure",
            "decrease",
            "annotation failed",
        ),
        (
            "let mut x = 0\n for i in 0..1 invariant x == 0 decreases 1 - i { x = 1 }",
            "E_INVARIANT_FAILED",
            "annotationFailure",
            "invariant",
            "annotation failed",
        ),
        (
            "let z: u8 = 0\n assert first(letter(65), letter(1 / z))",
            "E_DIVIDE_BY_ZERO",
            "guardFailure",
            "E_DIVIDE_BY_ZERO",
            "guard failed",
        ),
        (
            "let z: u8 = 0\n assert first(letter(1 / z), letter(2 / z))",
            "E_DIVIDE_BY_ZERO",
            "guardFailure",
            "E_DIVIDE_BY_ZERO",
            "guard failed",
        ),
    ];
    for (body, pilot_code, ir_kind, ir_code, message) in cases {
        let dir = fresh_directory().unwrap();
        let source = dir.join("review.lsr");
        fs::write(&source, format!("#[id(\"a3fc2b4958a8\")]\nfn letter(c: u8) -> bool {{ c >= 65 && c <= 90 }}\nfn first(a: bool, b: bool) -> bool {{ a }}\nfn entry() {{\n {body}\n}}\ntest \"pilot\" {{ entry() }}\n")).unwrap();
        let c = crate::lean::load(source.to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
        let reports = laser_pilot::run_tests(&c.files, c.tables.as_ref().unwrap(), None);
        assert_eq!(reports.len(), 1);
        let report = &reports[0];
        assert_eq!(report.status, "trap");
        assert!(
            report.message.as_ref().unwrap().starts_with(pilot_code),
            "{report:?}"
        );
        let span = report.span.unwrap();
        let pos = c.inputs.sources.pos(span.file, span.start);
        let checked = fragment::check(&c.files, c.tables.as_ref().unwrap(), "entry").unwrap();
        let snapshot = checked
            .print(
                &c.inputs.sources,
                fragment::Provenance {
                    source: "test",
                    semantics: "test",
                    relation: "test",
                },
            )
            .unwrap();
        let lean = |name: &str, run: bool| {
            let mut cmd = Command::new(crate::lean::lake());
            cmd.args(["env", "lean", "-R"]).arg(&dir);
            if run {
                cmd.arg("--run");
            } else {
                cmd.arg("-o").arg(dir.join(name).with_extension("olean"));
            }
            let result = cmd
                .arg(dir.join(name))
                .env("LEAN_PATH", &dir)
                .current_dir(validator())
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            String::from_utf8(result.stdout).unwrap()
        };
        for (name, text) in snapshot.modules {
            fs::write(dir.join(&name), text).unwrap();
            lean(&name, false);
        }
        let runner = format!(
            r#"import Program
import Validator.Showcase.FragmentV1Relation
import Lean
open Validator Validator.Showcase.FragmentV1
namespace DirectedFragment
def program := LaserFragment.program
end DirectedFragment
namespace FragmentRunner
{}
end FragmentRunner
def main : IO Unit := do
  let p := LaserFragment.program
  let result := match startChecked p [] [] (fun _ => 0) (fun _ => false) with
    | .error e => FragmentRunner.failure 0 "validateError" "" e
    | .ok c => FragmentRunner.outcomeFailure 0 (run p 100000 c).outcome
  IO.println result.compress
  for outcome in [Outcome.guardFailure ⟨"guard.lsr", 2, 3, []⟩ "E_ASSERT_FAILED",
      .annotationFailure .rank ⟨"rank.lsr", 4, 5, []⟩, .exhausted, .malformed "bad call",
      .normal, .returned []] do
    IO.println ((FragmentRunner.outcomeFailure 0 outcome).compress)
  IO.println ((FragmentRunner.observe 0 []).compress)
  IO.println ((FragmentRunner.startFailure 0 {{ p with functions := [] }} "missing entry").compress)
"#,
            include_str!("fragment_runner.lean")
        );
        fs::write(dir.join("Runner.lean"), runner).unwrap();
        let output = lean("Runner.lean", true);
        let rows = output
            .lines()
            .map(|s| Json::parse(s).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 9, "{output}");
        let expected = Json::parse(&format!(r#"{{"status":"failure","kind":"{ir_kind}","code":"{ir_code}","message":"{message}","site":{{"file":"review.lsr","line":{},"column":{},"inlineFrames":[]}}}}"#, pos.line, pos.col)).unwrap();
        let mut c = case("printed annotated for");
        c.expected_failure = Some(expected);
        assert_eq!(
            comparisons(&[c], &rows[..1]),
            (1, 0, 0),
            "{output}; Pilot: {report:?}"
        );
        for (row, kind) in rows[1..].iter().zip([
            "guardFailure",
            "annotationFailure",
            "exhausted",
            "malformed",
            "normal",
            "observationFailure",
            "setupError",
            "validateError",
        ]) {
            assert_eq!(row.get("status").and_then(Json::as_str), Some("failure"));
            assert_eq!(row.get("kind").and_then(Json::as_str), Some(kind));
            assert!(row.get("site").is_some());
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
