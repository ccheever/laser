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
    offsets(
        "--place-arm64=offsets,next=x1",
        include_str!("Offsets.lean"),
        18,
    );
    offsets(
        "--place-arm64=offsets,next=x1,minlen@w4",
        include_str!("SharedOffsets.lean"),
        12,
    );
}

fn offsets(pick: &str, proof: &str, words: usize) {
    let t = Trial::new("offsets");
    t.write("body.lsrk", include_str!("offsets.lsrk"));
    oracle(&t, include_str!("offsets.rs"));
    let body = t.run(
        LASER,
        &["query", "region", "body.lsrk", pick, "--value-input"],
        true,
    );
    let check = format!(
        "{body}{}{}{}{proof}",
        include_str!("../values_proof/Common.lean"),
        include_str!("Counted.lean"),
        include_str!("OffsetsSource.lean")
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
    assert!(report.contains(&format!(r#""direct_linked_words":{words},"#)));
    for field in [
        r#""region_calls":2000,"#,
        r#""cases":2000,"expected_cases":2000,"#,
        r#""direct_site_checked":true"#,
        r#""passed":true,"test_only":true,"proved":false,"selectable":false"#,
        r#""caller_value_input_blake3":null"#,
    ] {
        assert!(report.contains(field), "{field} absent: {report}");
    }
}

// @ref LLP 0049.006#proposal — transfer from the hand-written short
// code, and prove its new entry condition over the full caller domain.
#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn shared_count() {
    shared(Return::Placed)
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn shared_tail() {
    shared(Return::MoveCursor);
    shared(Return::ReuseCursor);
}

enum Return {
    Placed,
    MoveCursor,
    ReuseCursor,
}

fn shared(output: Return) {
    let t = Trial::new("shared");
    let source = pair_source();
    quote(&t, &source, SHORT);
    let base = combined(&t, "paired");
    let pick = "--place-arm64=pair_edit,a=x9,b=x12,minlen@w2";
    let ask = |tail: &[&str]| {
        let mut args = vec!["query", "region", "body.lsrk", pick];
        args.extend_from_slice(tail);
        t.run(LASER, &args, true)
    };
    let mut listing = ask(&["--listing"]);
    let (route, pins) = match output {
        Return::Placed => (pick, "[]"),
        Return::MoveCursor | Return::ReuseCursor => {
            listing = listing
                .replace("returns x4", "returns x0")
                .replace("mov x4,", "mov x0,");
            if matches!(output, Return::MoveCursor) {
                listing = listing
                    .replace("bind x0 =", "bind x8 =")
                    .replace("[x0]", "[x8]");
                assert_eq!(listing, include_str!("tail.lsrm"));
                ("arm.lsrm", "[(0,8),(4,0)]")
            } else {
                // Keep both live-in cursors. The return check compares
                // x4 with x0 separately after the final memory access.
                assert_eq!(listing, include_str!("left.lsrm"));
                ("arm.lsrm", "[]")
            }
        }
    };
    let body = quote(&t, &source, &listing);
    let unit = combined(&t, "paired");
    if matches!(output, Return::Placed) {
        assert_eq!(unit, ask(&["--value-input", "--caller", "paired"]));
    }
    let lib = transfer::LIB
        .strip_prefix("import LaserCheck.CallerModel\n")
        .unwrap();
    let replacement = transfer::replacement(&base, &unit);
    let proof = concat!(
        include_str!("../values_proof/Common.lean"),
        include_str!("../values_proof/Pair.lean"),
        include_str!("../values_proof/Route.lean"),
        include_str!("../values_proof/Connect.lean"),
        include_str!("Guard.lean"),
        include_str!("Shared.lean"),
        include_str!("../values_proof/Paths.lean"),
        "
theorem outer : Replacement.Direct.ConnectedTo (Split.spec false false) :=
  Shared.connected (by split_views)
#print axioms Shared.verified
#print axioms outer
#print axioms noSpare
#print axioms liveConflict"
    );
    let mut text = format!(
        "{base}{lib}{replacement}\ndef Shared.pins : Laser.Values.Block.Pins := {pins}\n{proof}"
    );
    let mut checks = vec!["Shared.verified", "outer", "noSpare", "liveConflict"];
    oracle(&t, include_str!("../splits/oracle.rs"));
    let right = if matches!(output, Return::ReuseCursor) {
        // @ref LLP 0049.006#load-order — the only edit moves a load after a branch.
        let next = listing.replace("    ldr x.l, [x0]\n", "").replace(
            "    cbz x.r, exit_0\n",
            "    cbz x.r, exit_0\n    ldr x.l, [x0]\n",
        );
        assert_eq!(next, include_str!("right.lsrm"));
        let trial = Trial::new("right-first");
        let next_body = quote(&trial, &source, &next);
        let next_unit = combined(&trial, "paired");
        let changed = transfer::replacement(&unit, &next_unit);
        text += &format!("\nnamespace Reordered\n{changed}\nend Reordered\n");
        text += include_str!("Order.lean");
        checks.extend(["moved", "reaches", "OnZero.order"]);
        Some((trial, next_body, next_unit))
    } else {
        None
    };
    let expected = checks
        .into_iter()
        .map(|k| format!("'{k}' depends on axioms: [propext, Classical.choice, Quot.sound]"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(super::lean(&t, &text, None).trim(), expected);
    replay_cases(&t, "paired", &body, &unit, 18, false, route);
    if let Some((trial, body, unit)) = right {
        oracle(&trial, include_str!("../splits/oracle.rs"));
        replay_cases(&trial, "paired", &body, &unit, 18, false, route);
    }
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean and Clang"]
fn mixed_element_widths() {
    let t = Trial::new("minlen-widths");
    t.write(
        "width.lsrk",
        "fn smaller(a:Slice[u8], b:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  if a.len<b.len: return as_u64(a.len)
  return as_u64(b.len)
@export_abi
pub fn widths(a:Slice[u8], b:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return smaller(a:,b:)
",
    );
    t.write(
        "width.lsrm",
        "machine arm64 smaller:
  bind w2 = minlen(b,a)
  returns x2
  start:
    lsr w2, w2, #0
    ret
",
    );
    t.write(
        "width.in",
        "[1,2,3] [4] => 1
[1] [2,3] => 1
[] [4] => 0
[255,2,3,1] [1,2,3] => 3
",
    );
    let report = t.run(
        LASER,
        &[
            "test-region",
            "width.lsrk",
            "width.lsrm",
            "--replay",
            "width.in",
            "--caller",
            "widths",
            "--exact-body",
            "--json",
        ],
        true,
    );
    for field in [
        r#""cases":4,"expected_cases":4,"#,
        r#""region_calls":4,"#,
        r#""direct_site_checked":true"#,
        r#""value_input_blake3":null"#,
        r#""passed":true,"test_only":true,"proved":false,"selectable":false"#,
    ] {
        assert!(report.contains(field), "{field} absent: {report}");
    }
}
