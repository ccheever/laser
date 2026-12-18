//! @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
use super::{NAMES, compile, lean, link, linked, setup};

#[test]
fn paired_willow_clear_matches_nested_history_edits() {
    let Some(t) = setup() else { return };
    let body = include_str!("clear.lsrm");
    let control = include_str!("control.S");
    t.write("line.lsrk", include_str!("../history.lsrk"));
    link(&t, control);
    let prepare = |image: &str| {
        for (name, source) in [
            ("Image", image),
            ("Names", NAMES),
            ("Nested", include_str!("../../../entry/Nested.lean")),
            ("Effects", include_str!("../../../entry/Effects.lean")),
            ("ArmBlock", include_str!("../../../entry/ArmBlock.lean")),
            ("Frame", include_str!("../../../entry/Frame.lean")),
            ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
            ("ClearSource", include_str!("ClearSource.lean")),
        ] {
            compile(&t, name, source);
        }
    };
    prepare(&linked(&t, body, true, &[]));
    let proof = include_str!("ClearMachine.lean");
    let check = compile(&t, "ClearMachine", proof);
    assert!(
        check.contains("'Willow.clear' depends on axioms"),
        "{check}"
    );
    compile(&t, "Checks", include_str!("Checks.lean"));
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

    // Even agreement between the linked image and an edited K body
    // cannot make the original store schedule proof pass.
    let wrong = body.replace("32*i", "16*i");
    let changed = control
        .replace("[x0, #32]", "[x0, #16]")
        .replace("[x0, #64]", "[x0, #32]")
        .replace("[x0, #96]", "[x0, #48]");
    link(&t, &changed);
    prepare(&linked(&t, &wrong, true, &[]));
    let err = lean(&t, "ClearMachine", proof, false);
    let line = proof
        .lines()
        .position(|l| l.starts_with("theorem pc8 "))
        .unwrap()
        + 1;
    let first = err
        .lines()
        .find(|s| s.contains(": error"))
        .expect("Lean diagnostic");
    assert!(
        first.starts_with(&format!("ClearMachine.lean:{line}:")) && err.contains("false"),
        "{err}"
    );
}
