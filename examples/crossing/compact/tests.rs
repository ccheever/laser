//! @ref LLP 0049.007#revision — ask the compiler again for each
//! source/listing pair. Keep evidence for the rejected image separate.
use super::{LASER, REFUTE, Trial, combined, lean, oracle, quote};
use laser_sunfish::blake3_hex;

const GT: &str = include_str!("compact.lsrk");
const NE: &str = include_str!("ne.lsrk");
const DIRECT: &str = include_str!("compact.lsrm");
const HELPER: &str = include_str!("helper.lsrm");
const COPIES: &str = include_str!("copied.lsrm");
const CALLER: &str = "run_compact";

fn instantiate(unit: &str, shape: &str, greater: bool) -> String {
    let eq = if greater {
        "unfold Direct.AllInputs Direct.trial Direct.portable\n  rw [Compact.nonzeroTest]"
    } else {
        ""
    };
    let common = include_str!("../values_proof/Common.lean");
    let induction = include_str!("../local/Counted.lean");
    let proof = include_str!("Compact.lean");
    let whole = include_str!("../values_proof/Whole.lean");
    format!(
        "{unit}{common}{induction}{proof}{whole}
theorem verified : Direct.AllInputs := by
  {eq}
  exact Compact.verified .{shape} Direct.trial.words (by decide +kernel)
theorem outer : Direct.ConnectedTo Whole.spec := Whole.connect verified
#print axioms outer"
    )
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn independent_cursors() {
    for (source, listing, shape, words) in [
        (NE, DIRECT, "direct", 10),
        (GT, HELPER, "helper", 14),
        (GT, COPIES, "copies", 12),
        (GT, DIRECT, "direct", 10),
        (GT, include_str!("x9.lsrm"), "", 10),
        (GT, include_str!("shared.lsrm"), "", 22),
    ] {
        let t = Trial::new("compact");
        let body = quote(&t, source, listing);
        let unit = combined(&t, CALLER);
        assert!(unit.starts_with(&body));
        if !shape.is_empty() {
            let result = lean(&t, &instantiate(&unit, shape, source == GT), None);
            assert!(
                result
                    .contains("'outer' depends on axioms: [propext, Classical.choice, Quot.sound]")
            );
        }
        oracle(&t, include_str!("oracle.rs"));
        let observe = include_str!("../values_proof/Observe.lean");
        let observed = lean(&t, &format!("{unit}{REFUTE}{observe}"), Some(CALLER));
        assert_eq!(observed.trim(), "2187/2187");
        let report = t.run(
            LASER,
            &[
                "test-region",
                "body.lsrk",
                "arm.lsrm",
                "--replay",
                "oracle.cases",
                "--caller",
                CALLER,
                "--exact-body",
                "--json",
            ],
            listing != COPIES,
        );
        if listing == COPIES {
            assert!(report.contains("validImage"), "{report}");
            continue;
        }
        for expected in [
            format!(r#""value_input_blake3":"{}""#, blake3_hex(body.as_bytes())),
            format!(
                r#""caller_value_input_blake3":"{}""#,
                blake3_hex(unit.as_bytes())
            ),
            format!(r#""direct_linked_words":{words},"#),
            r#""region_calls":2187,"#.into(),
            r#""direct_site_checked":true"#.into(),
            r#""passed":true,"test_only":true,"proved":false,"selectable":false"#.into(),
        ] {
            assert!(report.contains(&expected), "{expected} absent in {report}");
        }
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn wrong_increment() {
    let t = Trial::new("bump");
    let wrong = HELPER.replace("x.count, #1", "x.count, #2");
    let body = quote(&t, GT, &wrong);
    let counter = include_str!("Counter.lean");
    let result = lean(&t, &format!("{body}{REFUTE}{counter}"), None);
    assert!(
        result.contains("'wrongCount' depends on axioms: [propext, Classical.choice, Quot.sound]")
    );
}
