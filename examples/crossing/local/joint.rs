//! @ref LLP 0049.005#revision — one helper, checked origins,
//! direct machine sites, independent reference and alternative placements.
use super::{
    FULL, LASER, SHORT, Trial, combined, oracle, pair_source, quote, replay_cases, transfer,
};
use laser_sunfish::blake3_hex;

fn pair(caller: &str, choice: &str, pins: &str, counts: Option<(usize, usize)>) {
    let t = Trial::new("joint");
    let source = pair_source();
    let old = if counts.is_some() { FULL } else { SHORT };
    quote(&t, &source, old);
    let base = combined(&t, caller);
    let selector = format!("--place-arm64=pair_edit,{choice}");
    let ask = |tail: &[&str]| {
        let mut args = vec!["query", "region", "body.lsrk", &selector];
        args.extend_from_slice(tail);
        t.run(LASER, &args, true)
    };
    let mut text = ask(&["--listing"]);
    let (words, graph, lemma, extra) = if let Some((l, r)) = counts {
        let check = include_str!("Guard.lean");
        (
            21,
            selector.as_str(),
            "silent",
            format!(
                "{check}
theorem silent : Guard.quiet Replacement.Direct.trial {l} {r} ∧
    Guard.emptyEntry Replacement.Direct.trial := by
  constructor
  · check_quiet Replacement.Direct.trial {l}
  · check_empty Replacement.Direct.trial"
            ),
        )
    } else {
        // Author change to a saved listing. Only these two callers
        // prove the right view at least as long as the left.
        assert!(matches!(caller, "prefix" | "clipped"));
        for instruction in ["lsr w3, w3, #0", "cbz x3, done", "subs x3, x3, #1"] {
            let line = format!("    {instruction}\n");
            assert_eq!(text.matches(&line).count(), 1);
            text = text.replace(&line, "");
        }
        (
            18,
            "arm.lsrm",
            "restricted",
            format!(
                "{}
theorem restricted : ¬ Replacement.Direct.AllInputs :=
  Refute.separates Replacement.Direct.trial 0 0 (by decide)
    (1,[]) (0,[]) (by decide +kernel) (by decide)",
                super::REFUTE
            ),
        )
    };
    let body = quote(&t, &source, &text);
    let unit = combined(&t, caller);
    if counts.is_some() {
        assert_eq!(unit, ask(&["--value-input", "--caller", caller]));
    }
    transfer::prove(&t, caller, &base, &unit, pins, words, Some((lemma, &extra)));
    oracle(&t, include_str!("../splits/oracle.rs"));
    let report = replay_cases(&t, caller, &body, &unit, words, false, graph);
    assert!(report.contains(&format!(
        r#""region_blake3":"{}""#,
        blake3_hex(text.as_bytes())
    )));
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn both_counts() {
    pair("paired", "a=x9,b=x12", "[]", Some((2, 3)));
    pair("paired", "a=x12,b=x9", "[(9,12),(12,9)]", Some((2, 3)));
    pair(
        "paired",
        "a=x0,b=x3",
        "[(0,1),(1,2),(2,4),(3,5),(4,8),(5,6),(6,7),(9,0),(12,3)]",
        Some((4, 5)),
    );
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn single_count() {
    for caller in ["clipped", "prefix"] {
        pair(caller, "a=x9,b=x12", "[]", None);
    }
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn mixed_views() {
    let t = Trial::new("offsets");
    t.write("body.lsrk", include_str!("offsets.lsrk"));
    oracle(&t, include_str!("offsets.rs"));
    let pick = "--place-arm64=offsets,next=x1";
    let body = t.run(
        LASER,
        &["query", "region", "body.lsrk", pick, "--value-input"],
        true,
    );
    let check = format!(
        "{body}{}{}{}",
        include_str!("../values_proof/Common.lean"),
        include_str!("Counted.lean"),
        include_str!("Offsets.lean")
    );
    assert_eq!(
        super::lean(&t, &check, None).trim(),
        "'Offsets.verified' depends on axioms: [propext, Classical.choice, Quot.sound]"
    );
    let report = t.run(
        LASER,
        &[
            "test-region",
            "body.lsrk",
            pick,
            "--replay",
            "oracle.cases",
            "--exact-body",
            "--caller",
            "layout",
            "--json",
        ],
        true,
    );
    assert!(report.contains(&format!(
        r#""value_input_blake3":"{}""#,
        blake3_hex(body.as_bytes())
    )));
    for field in [
        r#""direct_linked_words":18,"#,
        r#""region_calls":2000,"#,
        r#""cases":2000,"expected_cases":2000,"#,
        r#""direct_site_checked":true"#,
        r#""passed":true,"test_only":true,"proved":false,"selectable":false"#,
        r#""caller_value_input_blake3":null"#,
    ] {
        assert!(report.contains(field), "{field} absent: {report}");
    }
}
