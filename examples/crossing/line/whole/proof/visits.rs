//! @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
//! Assemble matching altered images for proof tests only. Never run them.
use super::super::FIT;
use super::{CONTROL, NAMES, Trial, compile, lean, link, linked, setup};

const MASK: &str = include_str!("Mask.lean");
const VISIT: &str = include_str!("Visit.lean");

fn library(t: &Trial) {
    compile(t, "ArmBlock", include_str!("../../../entry/ArmBlock.lean"));
    compile(t, "Frame", include_str!("../../../entry/Frame.lean"));
}

fn read(t: &Trial, text: &str, assembly: &str) {
    link(t, assembly);
    let image = linked(t, text, true, &[]);
    for (name, src) in [
        ("Image", image.as_str()),
        ("Names", NAMES),
        ("Nested", include_str!("../../../entry/Nested.lean")),
        ("Effects", include_str!("../../../entry/Effects.lean")),
        ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
        ("Live", include_str!("../../../entry/Live.lean")),
    ] {
        compile(t, name, src);
    }
}

fn programs(t: &Trial) {
    for (name, src) in [
        ("Path", include_str!("../../../entry/Path.lean")),
        ("Trace", include_str!("../../../entry/Trace.lean")),
        ("Wide", include_str!("../../../entry/Wide.lean")),
    ] {
        compile(t, name, src);
    }
    let log = compile(t, "Mask", MASK);
    for name in ["pattern", "scatter", "reuse"] {
        assert!(
            log.contains(&format!("'Line.Mask.{name}' depends on axioms")),
            "{log}"
        );
    }
}

fn complete(t: &Trial) {
    programs(t);
    let log = compile(t, "Visit", VISIT);
    for name in ["twoVisits", "overflowRetry", "fullBytes", "badShape"] {
        assert!(
            log.contains(&format!("'Line.Visit.{name}' depends on axioms")),
            "{log}"
        );
    }
}

fn refusal(t: &Trial, module: &str, src: &str, theorem: &str, reason: &str) {
    let log = lean(t, module, src, false);
    let msg = log
        .lines()
        .find(|l| l.contains(": error"))
        .expect("Lean error");
    let index = msg
        .strip_prefix(&format!("{module}.lean:"))
        .and_then(|l| l.split(':').next()?.parse::<usize>().ok())
        .expect("Lean line");
    let failed = src
        .lines()
        .take(index)
        .filter_map(|l| l.strip_prefix("theorem "))
        .last()
        .and_then(|s| s.split_whitespace().next());
    assert_eq!(failed, Some(theorem), "{msg}");
    assert!(msg.contains(reason), "{msg}");
}

#[test]
fn two_visits_match_portable_edits_and_both_output_words() {
    let Some(t) = setup() else { return };
    library(&t);
    read(&t, include_str!("../fit-inline.lsrm"), CONTROL);
    complete(&t);
    let log = compile(
        &t,
        "WordChecks",
        include_str!("../../../entry/WordChecks.lean"),
    );
    assert!(
        log.contains("'ArmBlock.WordChecks.crossing' depends on axioms"),
        "{log}"
    );
    // Reorder the independent creation of the high mask bits.
    let swap = |src: &str, indent: &str| {
        src.replace(
            &format!("movk w1, #0x0302, lsl #16\n{indent}mov x4, #-1"),
            &format!("mov x4, #-1\n{indent}movk w1, #0x0302, lsl #16"),
        )
    };
    let moved = swap(FIT, "\t\t");
    assert!(linked(&t, &moved, false, &[]).contains("differs at word 13"));
    read(&t, &moved, &swap(CONTROL, "    "));
    complete(&t);
    // Swap two distinct endpoints. The frame and the mask proofs
    // still pass. The original ordered write trace must fail.
    let change = |s: &str| s.replace("stp w9, w10, [x3, #32]", "stp w10, w9, [x3, #32]");
    link(&t, CONTROL);
    assert!(linked(&t, &change(FIT), false, &[]).contains("differs at word 78"));
    read(&t, &change(FIT), &change(CONTROL));
    programs(&t);
    // Prove the counterexample positively. Continuing to elaborate
    // the remaining proofs from a failed premise can swamp Lean.
    let (base, _) = VISIT.split_once("theorem twice").unwrap();
    let counter = base.to_string()
        + r#"
theorem swapped :
    steps words started 16 exactFit.env 0 exactFit.args [] = false ∧
    steps words (fun _ k _ w => decide (k = 60 ∧ w.length = 24 ∧
        w[8]? = some (8224,55) ∧ w[9]? = some (8228,45))) 122
      exactFit.env 0 exactFit.args [] = true := by decide +kernel
#print axioms swapped
end Line.Visit
"#;
    let log = compile(&t, "Swapped", &counter);
    assert!(
        log.contains("'Line.Visit.swapped' depends on axioms"),
        "{log}"
    );
}

#[test]
fn two_visits_reject_reentry_and_stale_data() {
    let Some(t) = setup() else { return };
    library(&t);
    // The original interval-restricted trace silently excluded the
    // reentry. Require the edge check itself to fail.
    let back = |s: &str, indent: &str| {
        s.replace("b.hs Lbig", "b.hs Linside").replace(
            "dup v31.4s, w1",
            &format!("Linside:\n{indent}dup v31.4s, w1"),
        )
    };
    for (code, asm, pc, theorem, why) in [
        (
            back(FIT, "\t\t"),
            back(CONTROL, "    "),
            86,
            "closed",
            "proved that the proposition",
        ),
        (
            FIT.replace("dup v7.4s, v2.s[3]", "dup v31.4s, v2.s[3]"),
            CONTROL.replace("dup v7.4s, v2.s[3]", "dup v31.4s, v2.s[3]"),
            73,
            "closed",
            "proved that the proposition",
        ),
        (
            FIT.replace("#0x0302", "#0x0303"),
            CONTROL.replace("#0x0302", "#0x0303"),
            13,
            "pattern",
            "unsolved goals",
        ),
    ] {
        link(&t, CONTROL);
        let msg = linked(&t, &code, false, &[]);
        assert!(msg.contains(&format!("differs at word {pc}")), "{msg}");
        read(&t, &code, &asm);
        refusal(&t, "Mask", MASK, theorem, why);
    }
}
