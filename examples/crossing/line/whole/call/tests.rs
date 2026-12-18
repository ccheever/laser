//! @ref LLP 0049.019.007#revised-experiment
use super::{CONTROL, Trial, compile, linked, setup};

const PLACE: &str = include_str!("place.lsrm");
const ABI: &str = include_str!("abi.S");
const HIT: &str = include_str!("../hit-inline.lsrm");
const FIT: &str = include_str!("../fit-inline.lsrm");
const FLAGS: &[&str] = &[
    "--also-entry",
    "fit.lsrm",
    "--with-labels",
    "--with-caller",
    "place.lsrm",
];

fn common(t: &Trial) {
    for (name, src) in [
        ("ArmBlock", include_str!("../../../entry/ArmBlock.lean")),
        ("Frame", include_str!("../../../entry/Frame.lean")),
        ("Prefix", include_str!("../Prefix.lean")),
        ("Window", include_str!("../proof/Window.lean")),
        ("Shape", include_str!("../proof/Shape.lean")),
        ("Dispatch", include_str!("../proof/Dispatch.lean")),
        ("Tail", include_str!("../proof/Tail.lean")),
        ("Tiny", include_str!("../proof/Tiny.lean")),
        ("Hit", include_str!("../proof/Hit.lean")),
    ] {
        compile(t, name, src);
    }
}

fn replay(t: &Trial, image: &str, expect_failure: bool) -> Option<String> {
    for (name, src) in [
        ("Image", image),
        ("Names", include_str!("../../../entry/Names.lean")),
        ("Nested", include_str!("../../../entry/Nested.lean")),
        ("Effects", include_str!("../../../entry/Effects.lean")),
        ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
        ("Path", include_str!("../../../entry/Path.lean")),
        ("Trace", include_str!("../../../entry/Trace.lean")),
        ("Wide", include_str!("../../../entry/Wide.lean")),
        ("Sample", include_str!("../proof/Sample.lean")),
        ("Delivery", include_str!("../../../entry/Delivery.lean")),
        ("Bridge", include_str!("../../../entry/Bridge.lean")),
        ("Linked", include_str!("../proof/Linked.lean")),
        ("Source", include_str!("../proof/Source.lean")),
        ("Batch", include_str!("../proof/Batch.lean")),
        ("Advance", include_str!("../proof/Advance.lean")),
        ("Compose", include_str!("../proof/Compose.lean")),
        ("Joint", include_str!("../proof/Joint.lean")),
        ("Lines", include_str!("../proof/Lines.lean")),
        ("Inputs", include_str!("../../../entry/Inputs.lean")),
        ("Replay", include_str!("../../../entry/Replay.lean")),
        ("Open", include_str!("Open.lean")),
        ("Calls", include_str!("../../../entry/Calls.lean")),
        ("Storage", include_str!("Storage.lean")),
        ("Invoke", include_str!("Invoke.lean")),
        ("Through", include_str!("Through.lean")),
        ("Checked", include_str!("Checked.lean")),
        ("Controls", include_str!("Controls.lean")),
    ] {
        if expect_failure && name == "Checked" {
            return Some(super::lean(t, name, src, false));
        }
        let log = compile(t, name, src);
        let keys: &[&str] = match name {
            "Replay" => &["ArmBlock.Inputs.execute"],
            "Open" => &["Line.Edit.Joint.free"],
            "Through" => &["Line.Edit.Joint.through"],
            "Checked" => &["Line.Edit.Joint.checked", "Line.Edit.Joint.possible"],
            "Controls" => &[
                "Line.Edit.Joint.overwrittenCount",
                "Line.Edit.Joint.badSetup",
                "Line.Edit.Joint.discipline",
                "Line.Edit.Joint.relocations",
                "Line.Edit.Joint.masks",
            ],
            _ => &[],
        };
        for key in keys {
            assert!(log.contains(&format!("'{key}' depends on axioms")), "{log}");
        }
    }
    None
}

fn prepare(t: &Trial) {
    t.write("fit.lsrm", FIT);
    t.write("compare.c", include_str!("compare.c"));
    t.write("neon.rs", include_str!("../rust/rust.rs"));
    t.run(
        "rustc",
        &[
            "-O",
            "-C",
            "target-cpu=native",
            "-C",
            "panic=abort",
            "--edition=2024",
            "--crate-type=lib",
            "--emit=obj",
            "neon.rs",
            "-o",
            "neon.o",
        ],
        true,
    );
    t.write("gold.S", CONTROL);
}

fn link(t: &Trial, before: bool, reload: bool, clear: bool, abi: &str) {
    t.write("abi.S", abi);
    let mut args = vec!["-O3", "compare.c", "neon.o", "-o", "control"];
    if reload {
        args.push("-DRELOAD_COUNT");
    }
    if clear {
        args.push("-DCLEAR_COUNT");
    }
    args.extend(if before {
        ["abi.S", "gold.S"]
    } else {
        ["gold.S", "abi.S"]
    });
    t.run("clang", &args, true);
}

fn source(reload: bool, clear: bool) -> String {
    let mut code = PLACE.to_string();
    if reload {
        code = code.replace("lsr x2,packed,#32", "ldr w2,[slot,#4]");
    }
    if clear {
        code = code.replace("bl fit", "bl fit\n\t\tmov packed,x0");
    }
    code
}

#[test]
fn linked_caller_both_directions() {
    let Some(t) = setup() else { return };
    prepare(&t);
    common(&t);
    for (reload, clear) in [(false, false), (true, false), (true, true)] {
        t.write("place.lsrm", &source(reload, clear));
        for before in [true, false] {
            link(&t, before, reload, clear, ABI);
            let image = linked(&t, HIT, true, FLAGS);
            assert!(replay(&t, &image, false).is_none());
            let direction = if before {
                "caller.origin < peer0.origin ∧ caller.origin < mainEntry.origin"
            } else {
                "peer0.origin < caller.origin ∧ mainEntry.origin < caller.origin"
            };
            compile(
                &t,
                "Placement",
                &format!(
                    "import Image\nopen Laser.Portable\nexample : {direction} := by decide +kernel\n"
                ),
            );
            let log = t.run("./control", &[], true);
            assert!(log.contains("8233 comparisons passed"), "{log}");
        }
    }
}

// Altered images are never run. An operation mismatch, an invalid
// frame and a bad *value* in an otherwise valid caller differ.
#[test]
fn linked_caller_refusals() {
    let Some(t) = setup() else { return };
    prepare(&t);
    common(&t);
    for before in [true, false] {
        t.write("place.lsrm", PLACE);
        for (a, b) in [
            ("bl _gold_fit", "bl _gold_fit+4"),
            ("bl _gold_fit", "bl _gold_hit"),
            ("bl _gold_fit", "blr x9"),
            ("b _gold_hit", "b _gold_hit+4"),
            ("add x4,x6,#8", "add x4,x6,#4"),
            ("ldp x29,x30", "ldp x29,x17"),
        ] {
            let bad = ABI.replacen(a, b, 1);
            assert_ne!(bad, ABI);
            link(&t, before, false, false, &bad);
            let err = linked(&t, HIT, false, FLAGS);
            assert!(
                err.contains("Lean replay failed") && err.contains("caller.checked"),
                "{err}"
            );
        }
        // Matching instructions which reload from a different stack
        // extent must fail despite matching all declared GPR clobbers.
        t.write("place.lsrm", &PLACE.replace("[sp],#32", "[sp],#48"));
        link(
            &t,
            before,
            false,
            false,
            &ABI.replace("[sp],#32", "[sp],#48"),
        );
        let err = linked(&t, HIT, false, FLAGS);
        assert!(err.contains("caller.checked"), "{err}");
        t.write("place.lsrm", &source(false, true));
        link(&t, before, false, true, ABI);
        let image = linked(&t, HIT, true, FLAGS);
        // Replay the same obligations up to Checked.lean. Only the
        // implication from overwriting x8 to reloading should fail.
        let err = replay(&t, &image, true).unwrap();
        assert!(
            err.contains("clear = true") && err.contains("reload = true"),
            "{err}"
        );
        compile(
            &t,
            "Failure",
            r#"import Through
open Laser.Portable Line.Edit.Joint
example : caller.ops = schedule false true := by decide +kernel
"#,
        );
    }
    for (a, b, message) in [
        ("bl fit", "bl ghost", "linked destination"),
        ("b hit", "bl hit", "tail branch"),
        ("bl fit", "b fit", "tail branch"),
        ("mov x0,line", "mov x0,x18", "invalid caller operand"),
        ("#-32", "#-24", "invalid caller operand"),
        ("w1,w3", "w1,w1", "unsupported caller"),
        ("x5,x6", "x5", "expected caller clobbers"),
        ("arm64 place", "arm64 hit", "distinct caller"),
        ("#32\n\t\tadd", "#64\n\t\tadd", "invalid caller operand"),
    ] {
        let other = PLACE.replacen(a, b, 1);
        assert_ne!(other, PLACE);
        t.write("place.lsrm", &other);
        let err = linked(&t, HIT, false, FLAGS);
        assert!(err.contains(message), "{err}");
    }
}

#[test]
fn linked_caller_other_pair() {
    let Some(t) = setup() else { return };
    let clamp = include_str!("../../../entry/clamp.lsrm");
    let program = format!(
        "{}\n{}",
        include_str!("../../../entry/clamp.lsrk"),
        include_str!("parity.lsrk")
    );
    t.write("line.lsrk", &program);
    t.write("parity.lsrm", include_str!("parity.lsrm"));
    compile(&t, "ArmBlock", include_str!("../../../entry/ArmBlock.lean"));
    compile(&t, "Frame", include_str!("../../../entry/Frame.lean"));
    for reg in ["x9", "x13"] {
        let abi = include_str!("two.S").replace("x9", reg);
        let code = include_str!("two.lsrm").replace("x9", reg);
        t.write("two.lsrm", &code);
        super::link(&t, &abi);
        let image = linked(
            &t,
            clamp,
            true,
            &["--also-entry", "parity.lsrm", "--with-caller", "two.lsrm"],
        );
        for (name, src) in [
            ("Image", image.as_str()),
            ("Names", include_str!("../../../entry/Names.lean")),
            ("Nested", include_str!("../../../entry/Nested.lean")),
            ("Effects", include_str!("../../../entry/Effects.lean")),
            ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
            ("Path", include_str!("../../../entry/Path.lean")),
            ("Trace", include_str!("../../../entry/Trace.lean")),
            ("Wide", include_str!("../../../entry/Wide.lean")),
            ("Delivery", include_str!("../../../entry/Delivery.lean")),
            ("Bridge", include_str!("../../../entry/Bridge.lean")),
            ("Calls", include_str!("../../../entry/Calls.lean")),
            ("Clamp", include_str!("../../../entry/Clamp.lean")),
        ] {
            compile(&t, name, src);
        }
        let log = compile(&t, "Other", include_str!("Other.lean"));
        for thm in ["Two.portable", "Two.two"] {
            assert!(log.contains(&format!("'{thm}' depends on axioms")), "{log}");
        }
    }
}
