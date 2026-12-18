//! @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
//! @ref LLP 0049.019.004#carry-a-proof-across-schedules
use super::{NAMES, Trial, compile, lean, link, linked, setup};

fn prepare(t: &Trial, image: &str) {
    for (name, source) in [
        ("Image", image),
        ("Names", NAMES),
        ("Nested", include_str!("../../../entry/Nested.lean")),
        ("Effects", include_str!("../../../entry/Effects.lean")),
        ("ArmBlock", include_str!("../../../entry/ArmBlock.lean")),
        ("Frame", include_str!("../../../entry/Frame.lean")),
        ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
        ("Path", include_str!("../../../entry/Path.lean")),
        ("ClearSource", include_str!("ClearSource.lean")),
    ] {
        compile(t, name, source);
    }
}

#[test]
fn paired_willow_clear_matches_nested_history_edits() {
    let Some(t) = setup() else { return };
    let body = include_str!("clear.lsrm");
    let control = include_str!("control.S");
    t.write("line.lsrk", include_str!("../history.lsrk"));
    let proof = include_str!("ClearMachine.lean");
    for (machine, assembler) in [
        (body, control),
        (
            include_str!("paths/split.lsrm"),
            include_str!("paths/split.S"),
        ),
        (
            include_str!("paths/ahead.lsrm"),
            include_str!("paths/ahead.S"),
        ),
        (
            include_str!("paths/single.lsrm"),
            include_str!("paths/single.S"),
        ),
    ] {
        link(&t, assembler);
        prepare(&t, &linked(&t, machine, true, &[]));
        let check = compile(&t, "ClearMachine", proof);
        assert!(
            check.contains("'Willow.clear' depends on axioms"),
            "{check}"
        );
        compile(&t, "Checks", include_str!("Checks.lean"));
    }
    compile(&t, "Negative", include_str!("Negative.lean"));
    // A read-only comparison must reject a mutable parameter, even
    // when the procedure would return the expected result.
    let err = lean(
        &t,
        "Bridge",
        include_str!("../../../entry/Bridge.lean"),
        false,
    );
    assert!(err.contains("decide") && err.contains("false"), "{err}");

    // Compare with independent assembler changes, never execute them.
    for (a, b, pc) in [
        ("[x0, #64]", "[x0, #32]", 9),
        ("cbnz w3", "cbz w3", 5),
        ("subs w1, w1, #32", "subs w1, w1, #16", 12),
        ("dup v0.4s, w3", "dup v0.4s, w1", 6),
    ] {
        link(&t, &control.replace(a, b));
        let err = linked(&t, body, false, &[]);
        assert!(err.contains(&format!("differs at word {pc}")), "{err}");
    }
}

#[test]
fn paired_willow_rejects_matching_wrong_schedules() {
    let Some(t) = setup() else { return };
    let body = include_str!("clear.lsrm");
    let control = include_str!("control.S");
    t.write("line.lsrk", include_str!("../history.lsrk"));
    let proof = include_str!("ClearMachine.lean");
    // Even agreement between the linked image and an edited K body
    // cannot make the original store schedule proof pass.
    let reject = |wrong: &str, changed: &str, obligation: &str, n: u32| {
        link(&t, changed);
        prepare(&t, &linked(&t, wrong, true, &[]));
        let witness = include_str!("Counter.lean")
            .replace("length : Nat := 32", &format!("length : Nat := {n}"));
        let log = compile(&t, "Counter", &witness);
        assert!(log.contains("'Counter.counterexample'"), "{log}");
        let err = lean(&t, "ClearMachine", proof, false);
        let first = err
            .lines()
            .find(|s| s.contains(": error"))
            .expect("Lean diagnostic");
        let line: usize = first
            .strip_prefix("ClearMachine.lean:")
            .unwrap()
            .split(':')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let theorem = proof
            .lines()
            .take(line)
            .filter_map(|s| s.strip_prefix("theorem "))
            .last()
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        assert_eq!(theorem, obligation, "{err}");
        assert!(
            !first.contains("timeout")
                && !first.contains("recursion depth")
                && !first.contains("maximum number")
                && !first.contains("memory consumption"),
            "{err}"
        );
    };
    reject(
        &body.replace("32*i", "16*i"),
        &control
            .replace("[x0, #32]", "[x0, #16]")
            .replace("[x0, #64]", "[x0, #32]")
            .replace("[x0, #96]", "[x0, #48]"),
        "iteration",
        32,
    );
    // Same final bytes and footprint, opposite order of the four pairs.
    let stores: Vec<_> = control.lines().filter(|l| l.contains("stp ")).collect();
    let flipped = control.replace(
        &stores.join("\n"),
        &stores.into_iter().rev().collect::<Vec<_>>().join("\n"),
    );
    reject(&body.replace("32*i", "96-32*i"), &flipped, "iteration", 32);
    reject(
        &body.replace("0..<4", "0..<3"),
        &control.replace("    stp q0, q0, [x0, #96]\n", ""),
        "iteration",
        32,
    );
    // At 64 words the inverted branch exits after only the first 32.
    reject(
        &body.replace("b.ne Ltile", "b.eq Ltile"),
        &control.replace("b.ne Lwrite", "b.eq Lwrite"),
        "iteration",
        64,
    );
    reject(
        &body.replace("#-1", "#-2"),
        &control.replace("#-1", "#-2"),
        "startMachine",
        0,
    );
}
