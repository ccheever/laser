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
        ("Live", include_str!("../../../entry/Live.lean")),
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
        // @ref LLP 0049.019.005#decision-experiment
        let flat = linked(&t, machine, true, &[]);
        let helper = if machine == body {
            include_str!("paths/tile-inline.lsrm")
        } else if machine == include_str!("paths/split.lsrm") {
            include_str!("paths/split-inline.lsrm")
        } else {
            machine
        };
        let input = if machine != helper {
            let extracted = linked(&t, helper, true, &[]);
            assert_eq!(extracted, flat);
            extracted
        } else {
            flat
        };
        prepare(&t, &input);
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

// @ref LLP 0049.019.005#flags-and-stopping-rules
#[test]
fn inline_flags_have_an_entry_and_a_real_exit() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("../history.lsrk"));
    let body = include_str!("paths/split-inline.lsrm");
    link(&t, include_str!("paths/split.S"));
    let check = |text: &str| super::super::inspect(&t, text, false, &[]);
    let simple = body
        .replace(
            "\tentry:",
            "\tinline fn count(edit n:w):\n\t\tsets nzcv\n\t\tsubs n,n,#16\n\tentry:",
        )
        .replace("subs len,len,#16", "count(edit n: len)");
    assert_eq!(linked(&t, body, true, &[]), linked(&t, &simple, true, &[]));
    let private = simple.replace("sets nzcv", "clobber nzcv");
    assert!(check(&private).contains("undefined or inconsistent nzcv"));
    let nested=simple.replace("\tentry:","\tinline fn outer(edit n:w):\n\t\tsets nzcv\n\t\tcmp n,#1\n\t\tcount(edit n: n)\n\tentry:")
        .replace("count(edit n: len)","outer(edit n: len)");
    super::super::inspect(&t, &nested, true, &[]);
    let lost = nested.replacen("sets nzcv", "clobber nzcv", 1);
    assert!(check(&lost).contains("missing exported nzcv"));
    // The outer cmp cannot satisfy the nested ccmp that reads old flags.
    let stale = nested.replace("subs n,n,#16", "ccmp n,n,#2,ls\n\t\tsubs n,n,#16");
    assert!(check(&stale).contains("undefined or inconsistent nzcv"));
    let missing = nested.replace("outer(edit n:w):\n\t\tsets nzcv", "outer(edit n:w):");
    assert!(check(&missing).contains("undeclared register or flag write"));
    // A helper may locally initialize flags. This still destroys the
    // caller's earlier SUBS condition on the subsequent branch.
    let late = body
        .replace(
            "\tentry:",
            "\tinline fn test(n:w):\n\t\tclobber nzcv\n\t\tcmp n,#1\n\tentry:",
        )
        .replace("b.ne Ltile", "test(n: len)\n\t\tb.ne Ltile");
    assert!(check(&late).contains("undefined or inconsistent nzcv"));
    let shifted = body.replace("offset: -32", "offset: -16");
    assert!(linked(&t, &shifted, false, &[]).contains("differs at word"));
    let missing = body.replace("stores base:", "base:");
    assert!(check(&missing).contains("undeclared store base"));
}

#[test]
fn inline_outputs_cannot_keep_stale_bits() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("../history.lsrk"));
    let body = include_str!("paths/split-inline.lsrm");
    for (head, ins, call) in [
        ("out a:w", "movk a,#0", "out a: result"),
        ("out a:v,b:w", "mov a.s[0],b", "out a: v5,b: result"),
        ("out a:w", "add a,a,#1", "out a: result"),
    ] {
        let text = body
            .replace(
                "\tentry:",
                &format!("\tinline fn change({head}):\n\t\t{ins}\n\tentry:"),
            )
            .replace("\tLtile:", &format!("\t\tchange({call})\n\tLtile:"));
        let log = super::super::inspect(&t, &text, false, &[]);
        assert!(
            log.contains("output before definition") && log.contains("change called at"),
            "{ins}: {log}"
        );
    }
}

// @ref LLP 0049.017.010.003#moving-machine-control-flow
// Only words and label locations may differ. In particular never import
// a proof under a changed portable definition, signature or frame.
fn alternative(base: &str, target: &str, name: &str) -> String {
    let fixed = |image: &str| {
        image
            .lines()
            .filter(|s| !s.starts_with("def words ") && !s.starts_with("def labels "))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(fixed(base), fixed(target));
    let mut words = target.lines().filter_map(|s| s.strip_prefix("def words "));
    let body = words.next().unwrap();
    assert!(words.next().is_none());
    format!("def {name} {body}\n")
}

#[test]
fn paired_willow_route_preserves_clear_and_rejects_inclusive_limit() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("../history.lsrk"));
    link(&t, include_str!("control.S"));
    let base = linked(&t, include_str!("clear.lsrm"), true, &[]);
    let asm = include_str!("route/control.S");
    link(&t, asm);
    let moved = linked(&t, include_str!("route/trial.lsrm"), true, &[]);
    link(&t, &asm.replace("b.hi", "b.hs"));
    let wrong = linked(&t, include_str!("route/wrong.lsrm"), true, &[]);
    // One shared input binds the proof links to both measured symbols.
    let words = |s: &str| {
        s.lines()
            .find(|line| line.starts_with("def words "))
            .unwrap()
            .to_owned()
    };
    let source = &moved[moved.find("def primary : Definition").unwrap()..];
    let shared = format!("{source}{}\n{}\n", words(&base), words(&moved));
    assert_eq!(shared, include_str!("route/inputs.txt"));
    let input = alternative(&base, &moved, "replacement") + &alternative(&base, &wrong, "wrong");
    prepare(&t, &base);
    for (name, source) in [
        ("ClearMachine", include_str!("ClearMachine.lean")),
        ("Route", include_str!("../../../entry/Route.lean")),
        ("FlagsLink", include_str!("../../../entry/FlagsLink.lean")),
        ("MatchOps", include_str!("../../../entry/MatchOps.lean")),
        ("Routes", include_str!("../../../entry/Routes.lean")),
        ("RouteTests", include_str!("../../../entry/RouteTests.lean")),
        ("Move", include_str!("../../../entry/Move.lean")),
        ("MoveEdit", include_str!("../../../entry/MoveEdit.lean")),
        ("Checks", include_str!("Checks.lean")),
        ("Alternatives", input.as_str()),
    ] {
        compile(&t, name, source);
    }
    let check = compile(&t, "Change", include_str!("route/Change.lean"));
    assert_eq!(
        check.trim(),
        "'Willow.rescheduled' depends on axioms: [propext, Classical.choice, Quot.sound]"
    );
    eprintln!("linked Willow route checked by Lean including the boundary counterexample");
    check_allocation(&t, &base);
}

// @ref LLP 0049.017.010.003#following-values-across-register-choices
fn check_allocation(t: &Trial, base: &str) {
    let asm = include_str!("values/control.S");
    link(t, asm);
    let changed = linked(t, include_str!("values/trial.lsrm"), true, &[]);
    link(t, &asm.replace("#128", "#96"));
    let wrong = linked(t, include_str!("values/wrong.lsrm"), true, &[]);
    let words = changed
        .lines()
        .find(|s| s.starts_with("def words "))
        .unwrap();
    let source = &changed[changed.find("def primary : Definition").unwrap()..];
    assert_eq!(
        format!("{source}{words}\n"),
        include_str!("values/input.txt")
    );

    // The only permitted change outside the words and labels is the
    // explicitly named alternative frame. Check both target signatures.
    let expected = base
        .replace(
            "def gpr : List Nat := [0, 1, 3]",
            "def gpr : List Nat := [0, 1, 9]",
        )
        .replace("def simd : List Nat := [0]", "def simd : List Nat := [4]");
    assert_ne!(expected, base);
    let input = alternative(&expected, &changed, "changed")
        + &alternative(&expected, &wrong, "shortStride");
    for (name, source) in [
        (
            "Observation",
            include_str!("../../../entry/Observation.lean"),
        ),
        // In the byte replay these definitions already live in ArmEdit.
        (
            "Values",
            concat!("import Path\n", include_str!("../../../entry/Values.lean")),
        ),
        (
            "SameEffects",
            include_str!("../../../entry/SameEffects.lean"),
        ),
        (
            "CarryValues",
            include_str!("../../../entry/CarryValues.lean"),
        ),
        ("ValueTests", include_str!("../../../entry/ValueTests.lean")),
        ("ValueEdit", include_str!("../../../entry/ValueEdit.lean")),
        ("Reordered", input.as_str()),
    ] {
        compile(t, name, source);
    }
    let log = compile(t, "Reorder", include_str!("values/Reorder.lean"));
    assert_eq!(
        log.trim(),
        "'Willow.allocated' depends on axioms: [propext, Classical.choice, Quot.sound]"
    );
    eprintln!("linked Willow register allocation and stride counterexample checked by Lean");
}

// @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
#[test]
fn inline_exits_unwind_only_the_departing_flags() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("../history.lsrk"));
    let guard = "	inline fn first(n:w,reject:label):
		sets nzcv
		cmp n,#0
		b.eq reject
		ccmp n,n,#0,ne
	inline fn outer(len:w,failed:label):
		sets nzcv
		first(n: len,reject: failed)
		cmp len,#0
";
    let body = include_str!("clear.lsrm")
        .replace("\tentry:", &format!("{guard}\tentry:"))
        .replace("cbz len,Lbad", "outer(len: len,failed: early)")
        .replace("\tLbad:", "\tearly:\n\t\tcsel w3,w1,w1,eq\n\tLbad:");
    let check = |code: &str, ok| super::super::inspect(&t, code, ok, &[]);
    check(&body, true);
    // The CCMP on a non-exiting path still has its incoming flags.
    let inner = body.replacen("sets nzcv", "clobber nzcv", 1);
    assert!(check(&inner, false).contains("missing exported nzcv"));
    let private = body.replace("sets nzcv", "clobber nzcv");
    assert!(check(&private, false).contains("undefined or inconsistent nzcv"));
    check(&private.replace("csel w3,w1,w1,eq", "mov w3,w1"), true);
    let outer = body.replace("sets nzcv\n\t\tfirst", "clobber nzcv\n\t\tfirst");
    assert!(check(&outer, false).contains("undefined or inconsistent nzcv"));
    // Export must be possible on the first edge, not just the last.
    let late = body.replace(
        "cmp n,#0\n\t\tb.eq reject\n\t\tccmp n,n,#0,ne",
        "cbz n,reject\n\t\tcmp n,#0",
    );
    assert!(check(&late, false).contains("missing exported nzcv"));
}

#[test]
fn inline_reentry_cannot_keep_an_old_result() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("../history.lsrk"));
    let body = include_str!("clear.lsrm")
        .replace("\tentry:\n\t\tcbz len,Lbad",
            "\tinline fn again(edit n:w,done:label):\n\t\tcbz n,done\n\t\tsub n,n,#1\n\tentry:\n\t\tlet count=again(edit n: len,done: read).n\n\t\tb entry\n\tread:")
        .replace("cmp len,#16","cmp count,#16");
    let check = |code: &str, ok| super::super::inspect(&t, code, ok, &[]);
    check(
        &body
            .replace("let count=again", "again")
            .replace("done: read).n", "done: read)")
            .replace("cmp count,#16", "cmp len,#16"),
        true,
    );
    assert!(check(&body, false).contains("exit bypasses result"));
}
