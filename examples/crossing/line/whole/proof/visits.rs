//! @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
//! @ref LLP 0049.019.005#first-eligible-visit
//! Assemble matching altered images for proof tests only. Never run them.
use super::super::FIT;
use super::{CONTROL, NAMES, Trial, compile, lean, link, linked, setup};

const INLINE: &str = include_str!("../fit-inline.lsrm");
const ORIGIN: &str = include_str!("Origin.lean");
const MASK: &str = include_str!("Mask.lean");
const VISIT: &str = include_str!("Visit.lean");

fn library(t: &Trial) {
    compile(t, "ArmBlock", include_str!("../../../entry/ArmBlock.lean"));
    compile(t, "Frame", include_str!("../../../entry/Frame.lean"));
}

fn read(t: &Trial, text: &str, assembly: &str) {
    link(t, assembly);
    let image = linked(t, text, true, &["--with-labels"]);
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

fn trace(t: &Trial) {
    for (name, src) in [
        ("Path", include_str!("../../../entry/Path.lean")),
        ("Trace", include_str!("../../../entry/Trace.lean")),
        ("Wide", include_str!("../../../entry/Wide.lean")),
        ("Sample", include_str!("Sample.lean")),
    ] {
        compile(t, name, src);
    }
}

fn programs(t: &Trial) {
    trace(t);
    compile(t, "Gate", include_str!("../../../entry/Gate.lean"));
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
    let log = compile(t, "Origin", ORIGIN);
    assert!(
        log.contains("'Line.Mask.origin' depends on axioms"),
        "{log}"
    );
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
    read(&t, INLINE, CONTROL);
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
    checkBoth = false ∧
    visit words Mask.useMask
      (visit words Mask.useMask (fun _ _ _ w => decide (w.length = 24 ∧
        w[8]? = some (8224,55) ∧ w[9]? = some (8228,45))))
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

#[test]
fn two_visits_survive_an_interior_relayout_and_reversed_generated_consumers() {
    let Some(t) = setup() else { return };
    library(&t);
    // Change the used/nonempty paths, padding, loop length and
    // epilogue. Align only the inner loop to 16. Still demand 32
    // at entry. The portable source and both proofs stay identical.
    let change = |s: &str, i: &str, label: &str| {
        s.replacen(
            &format!("mov x8, #0\n{i}cbz w4, Lnew\n{i}ldur w8, [x3, #-4]"),
            &format!(
                "cbz w4, Lempty\n{i}ldur w8, [x3, #-4]\n{i}b Lnew\n{label}Lempty:\n{i}mov x8, #0"
            ),
            1,
        )
        .replacen(
            "add x3, x3, #96",
            &format!("add x3, x3, #32\n{i}add x3, x3, #64"),
            1,
        )
        .replacen(
            &format!("str x8, [x6]\n{i}mov w0, #0"),
            &format!("mov w0, #0\n{i}str x8, [x6]"),
            1,
        )
    };
    let moved = change(INLINE, "\t\t", "\t")
        .replace("align 32\n\tLbig:", "align 16\n\tLbig:")
        .replace("4..<8:", "7..>3:");
    let mut tables = (4..8)
        .map(|v| format!("    tbl v{v}.16b, {{v{v}.16b}}, v31.16b"))
        .collect::<Vec<_>>();
    let original = tables.join("\n");
    tables.reverse();
    let asm = change(CONTROL, "    ", "")
        .replace(".p2align 5\nLbig:", ".p2align 4\nLbig:")
        .replace(&original, &tables.join("\n"));
    link(&t, CONTROL);
    assert!(linked(&t, &moved, false, &["--with-labels"]).contains("differs at word"));
    read(&t, &moved, &asm);
    complete(&t);
}

#[test]
fn two_visits_distinguish_names_from_facts() {
    let Some(t) = setup() else { return };
    link(&t, CONTROL);
    let plain = linked(&t, INLINE, true, &[]);
    let names = linked(&t, INLINE, true, &["--with-labels"]);
    assert!(!plain.contains("machineLabels"));
    assert!(names.contains("def machineLabels : List (List Nat × Nat)"));
    assert_eq!(
        plain.lines().collect::<Vec<_>>(),
        names
            .lines()
            .filter(|l| !l.starts_with("def machineLabels"))
            .collect::<Vec<_>>()
    );
    let no_markers = INLINE
        .replace("\tLpattern:\n", "")
        .replace("\tLscatter:\n", "")
        .replace("\tLadded:\n", "");
    let words = |s: &str| {
        s.lines()
            .find(|l| l.starts_with("def words "))
            .unwrap()
            .to_owned()
    };
    assert_eq!(words(&plain), words(&linked(&t, &no_markers, true, &[])));
    assert!(linked(&t, INLINE, false, &["--with-labels", "--with-labels"]).contains("duplicate"));
    assert!(
        super::super::inspect(&t, INLINE, false, &["--with-labels"])
            .contains("requires --with-source")
    );
    library(&t);
    read(&t, &no_markers, CONTROL);
    let absent = MASK.split_once("def header").unwrap().0;
    let missing = lean(&t, "Missing", &format!("{absent}\nend Line.Mask\n"), false);
    assert!(
        missing.contains("decide") && missing.contains("Lpattern"),
        "{missing}"
    );
    // Fit has 13 labels. Cross the grouping threshold and resolve
    // names in both groups using a fresh Lean import each time.
    for count in [64, 65, 4096] {
        let mut aliases = String::new();
        let last = count - 14;
        for n in 0..=last {
            aliases.push_str(&format!("\tz{n:04}:\n"));
        }
        let body = INLINE.replace("\tentry:", &format!("\tentry:\n{aliases}"));
        let image = linked(&t, &body, true, &["--with-labels"]);
        compile(&t, "Image", &image);
        compile(&t, "Names", NAMES);
        compile(
            &t,
            "Aliases",
            &format!(
                r#"
import Names
open Laser.Portable
example : machineLabels.length = {count} := by decide +kernel
example : location machineLabels "z0000" = location machineLabels "entry" ∧
    location machineLabels "z{last:04}" = location machineLabels "entry" ∧
    location machineLabels "Lpattern" < location machineLabels "Lscatter" := by decide +kernel
"#
            ),
        );
    }
    // Same words and label set. A wrong but reachable name is no proof.
    let inverted = INLINE
        .replace("Lscatter:", "Lheld:")
        .replace("Ladded:", "Lscatter:")
        .replace("Lheld:", "Ladded:");
    read(&t, &inverted, CONTROL);
    let checks = MASK.split_once("def span").unwrap().0;
    let prefix = format!("{checks}\nend Line.Mask\n");
    refusal(&t, "Mask", &prefix, "layout", "proved that the proposition");
}

#[test]
fn two_visits_transfer_to_the_generated_search_labels() {
    let Some(t) = setup() else { return };
    library(&t);
    for body in [
        include_str!("../hit-inline.lsrm"),
        include_str!("../hit-blocks.lsrm"),
    ] {
        read(&t, body, CONTROL);
        trace(&t);
        let log = compile(&t, "Handoff", include_str!("Handoff.lean"));
        assert!(
            log.contains("'Line.Visit.Handoff.tie' depends on axioms"),
            "{log}"
        );
    }
}

#[test]
fn two_visits_reject_bypassing_a_correct_setup_or_skipping_the_lookups() {
    let Some(t) = setup() else { return };
    library(&t);
    let prefix = VISIT.split_once("theorem twice").unwrap().0;
    // The same values reach the loop. Only the *earlier* producer ran.
    // The original setup and lookups still satisfy all local theorems.
    let bypass = |s: &str, i: &str, marker: &str| {
        let copy = [
            "mov w1, #0x0100",
            "movk w1, #0x0302, lsl #16",
            "mov x4, #-1",
            "dup v31.4s, w1",
            "mov v31.d[0], x4",
            "cbnz w4, Lbig",
        ]
        .join(&format!("\n{i}"));
        s.replacen(marker, &format!("{i}{copy}\n{marker}"), 1)
    };
    let code = bypass(FIT, "\t\t", "\tLpattern:");
    let asm = bypass(CONTROL, "    ", "    // TBL selects");
    read(&t, &code, &asm);
    programs(&t);
    let witness = r#"
example : checkBoth = false ∧
    Wide.check words (pack 48 1176) (exactFit.records 48) exactFit.env 0 exactFit.args [] = true ∧
    visit words Mask.setup (fun _ _ _ _ => true) exactFit.env 0 exactFit.args [] = false :=
  by decide +kernel
end Line.Visit
"#;
    compile(&t, "Bypass", &format!("{prefix}{witness}"));
    let first = ORIGIN.split_once("theorem onlyEntry").unwrap().0;
    let check = format!(
        "{first}
theorem rejected : Gate.check words side setup = false := by decide +kernel
#print axioms rejected
end Line.Mask
"
    );
    let reject_edge = || {
        let log = compile(&t, "OtherEntry", &check);
        assert!(
            log.contains("'Line.Mask.rejected' depends on axioms"),
            "{log}"
        );
    };
    reject_edge();

    // Only a nonempty old line with a positive width takes the
    // bypass. The four examples and the exact-fit route all pass.
    // The all-path theorem must still reject the extra edge.
    read(
        &t,
        &code.replace("cbnz w4", "cbnz w8"),
        &asm.replace("cbnz w4", "cbnz w8"),
    );
    programs(&t);
    compile(&t, "Visit", VISIT);
    let reaches = r#"
example : visit words Mask.setup (fun _ _ _ _ => true) retry.env 0 retry.args [] = false ∧
    visit words Mask.header (fun _ _ s _ => decide (s.v 31 = Mask.expected))
      retry.env 0 retry.args [] = true := by decide +kernel
end Line.Visit
"#;
    compile(&t, "OtherRoute", &format!("{prefix}{reaches}"));
    reject_edge();

    // On exhaustion, repeat the four lookups with w1 cleared and
    // leave before another store. Same answer, wrong visit count.
    let extra = |s: &str, i: &str, label: &str| {
        s.replacen(
            "add v0.4s, v0.4s, v4.4s",
            &format!("cbz w1, Lsmall\n{i}add v0.4s, v0.4s, v4.4s"),
            1,
        )
        .replacen(
            "b.hs Lbig",
            &format!("b.hs Lagain\n{i}mov w1, #0\n{i}b Lscatter\n{label}Lagain:\n{i}b.hs Lbig"),
            1,
        )
    };
    let code = extra(FIT, "\t\t", "\t");
    let asm = extra(CONTROL, "    ", "").replacen("    tbl v4.", "Lscatter:\n    tbl v4.", 1);
    read(&t, &code, &asm);
    programs(&t);
    let witness = r#"
example : checkBoth = false ∧
    Wide.check words (pack 48 1176) (exactFit.records 48) exactFit.env 0 exactFit.args [] = true ∧
    visit words Mask.useMask (visit words Mask.useMask
      (visit words Mask.useMask (fun _ _ _ w => decide (w = exactFit.records 48))))
      exactFit.env 0 exactFit.args [] = true := by decide +kernel
end Line.Visit
"#;
    compile(&t, "Extra", &format!("{prefix}{witness}"));
}
