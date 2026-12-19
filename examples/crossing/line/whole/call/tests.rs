//! @ref LLP 0049.019.007#revised-experiment
use super::{CONTROL, Trial, compile, linked, setup};

#[path = "registers.rs"]
mod registers;

#[path = "cascade.rs"]
mod cascade;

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

fn replay(
    t: &Trial,
    image: &str,
    reload: bool,
    bytes: u32,
    expect_failure: bool,
) -> Option<String> {
    let request = format!(
        "import Invoke\nopen Line.Edit.Joint\ndef requested : Channel := .{}\ndef reservation : Nat := {bytes}\n",
        if reload { "cell" } else { "packed" }
    );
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
        ("Legs", include_str!("../../../entry/Legs.lean")),
        ("Carry", include_str!("../../../entry/Carry.lean")),
        ("Storage", include_str!("Storage.lean")),
        ("Invoke", include_str!("Invoke.lean")),
        ("Continue", include_str!("../../../entry/Continue.lean")),
        ("Through", include_str!("Through.lean")),
        ("Demand", include_str!("../../../entry/Demand.lean")),
        ("Probe", include_str!("Probe.lean")),
        ("Request", request.as_str()),
        ("Space", include_str!("Space.lean")),
        ("Checked", include_str!("Checked.lean")),
        ("Controls", include_str!("Controls.lean")),
    ] {
        if expect_failure && name == "Checked" {
            return Some(super::lean(t, name, src, false));
        }
        let log = compile(t, name, src);
        let keys: &[&str] = match name {
            "Carry" => &["ArmBlock.Frame.kept.bank_eq"],
            "Legs" => &["ArmBlock.Link.pair"],
            "Replay" => &["ArmBlock.Inputs.execute"],
            "Open" => &["Line.Edit.Joint.free"],
            "Probe" => &["Line.Edit.Joint.Probe.refused"],
            "Through" => &["Line.Edit.Joint.through"],
            "Checked" => &[
                "Line.Edit.Joint.supplied",
                "Line.Edit.Joint.checked",
                "Line.Edit.Joint.possible",
            ],
            "Controls" => &[
                "Line.Edit.Joint.distinct",
                "Line.Edit.Joint.challenges",
                "Line.Edit.Joint.unusedLoad",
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

fn placement(t: &Trial, before: bool) {
    let direction = if before {
        "caller.origin < peer0.origin ∧ caller.origin < mainEntry.origin"
    } else {
        "peer0.origin < caller.origin ∧ mainEntry.origin < caller.origin"
    };
    compile(
        t,
        "Placement",
        &format!("import Image\nopen Laser.Portable\nexample : {direction} := by decide +kernel\n"),
    );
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
            assert!(replay(&t, &image, reload, 32, false).is_none());
            placement(&t, before);
            let log = t.run("./control", &[], true);
            assert!(log.contains("8238 comparisons passed"), "{log}");
        }
    }
    // @ref LLP 0049.017.010.003#share-the-edit-step-with-concrete-replay
    compile(&t, "StoreTests", include_str!("../../../entry/StoreTests.lean"));
}

// Reverse the spilled words, move them up, save packed into x10
// before destroying x8, and issue the consumers in a different order.
const REORDERED: &str = include_str!("place-copy.lsrm");

fn reshuffled_abi() -> String {
    let (header, body) = ABI.split_once("    stp w3").unwrap();
    let (_, check) = body.split_once("    b _gold_hit").unwrap();
    format!(
        "{header}    stp w7,w3,[sp,#24]
    bl _gold_fit
    mov x10,x8
    mov x8,x0
    add x4,x6,#8
    mov x0,x2
    lsr x2,x10,#32
    ldp w3,w1,[sp,#24]
    ldp x29,x30,[sp],#32
    b _gold_hit{check}"
    )
}

#[test]
fn linked_caller_reordered() {
    let Some(t) = setup() else { return };
    prepare(&t);
    common(&t);
    let abi = reshuffled_abi();
    t.write("place.lsrm", REORDERED);
    for before in [true, false] {
        link(&t, before, false, false, &abi);
        let image = linked(&t, HIT, true, FLAGS);
        assert!(replay(&t, &image, false, 32, false).is_none());
        placement(&t, before);
        let log = t.run("./control", &[], true);
        assert!(log.contains("8238 comparisons passed"), "{log}");
    }
}

fn lost(t: &Trial) {
    let image = linked(t, HIT, true, FLAGS);
    // A real bad argument fails at the handoff. Independently
    // refute both ways to supply it, including the exact loss index.
    let err = replay(t, &image, false, 32, true).unwrap();
    assert!(
        err.contains("unsolved goals") && err.contains("case used"),
        "{err}"
    );
    let log = compile(
        t,
        "Failure",
        r#"import Probe
open Laser.Portable Line.Edit.Joint Line.Edit.Joint.Probe
#eval diagnose .packed caller.ops 32
theorem lost : diagnose .packed caller.ops 32 = some (.countW2 3 0 (some 4)) := by decide +kernel
theorem neither : ¬ ∃ how, Supplies how caller.ops 32 := by
  rintro ⟨how,h⟩
  cases how <;> exact refused (by decide +kernel) h
#print axioms neither
"#,
    );
    assert!(
        log.contains("countW2 3 0 (some 4)") && log.contains("'neither' depends on axioms"),
        "{log}"
    );
}

#[test]
fn linked_caller_copy_too_late() {
    let Some(t) = setup() else { return };
    prepare(&t);
    common(&t);
    let abi = reshuffled_abi();
    let early = REORDERED.replace(
        "mov carry,packed\n\t\tmov packed,x0",
        "mov packed,x0\n\t\tmov carry,packed",
    );
    let bad = abi.replace("mov x10,x8\n    mov x8,x0", "mov x8,x0\n    mov x10,x8");
    assert_ne!(REORDERED, early);
    assert_ne!(abi, bad);
    t.write("place.lsrm", &early);
    for before in [true, false] {
        link(&t, before, false, false, &bad);
        lost(&t);
        placement(&t, before);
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
        lost(&t);
        placement(&t, before);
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
    for reg in ["x9", "x13", "x15", "direct"] {
        let (abi, code) = if reg == "direct" {
            (
                include_str!("two.S")
                    .replace("add x9,", "add x1,")
                    .replace("    mov x1,x9\n", ""),
                include_str!("two.lsrm")
                    .replace("add dst,", "add x1,")
                    .replace("\t\tmov x1,dst\n", "")
                    .replace(",x9,nzcv", ",nzcv")
                    .replace("dst=x9,", ""),
            )
        } else {
            (
                include_str!("two.S").replace("x9", reg),
                include_str!("two.lsrm").replace("x9", reg),
            )
        };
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
            ("Legs", include_str!("../../../entry/Legs.lean")),
            ("Clamp", include_str!("../../../entry/Clamp.lean")),
        ] {
            compile(&t, name, src);
        }
        compile(&t, "Parity", include_str!("Parity.lean"));
        let log = compile(&t, "Other", include_str!("Other.lean"));
        for thm in ["Two.supplied", "Two.portable", "Two.two"] {
            assert!(log.contains(&format!("'{thm}' depends on axioms")), "{log}");
        }
    }
}
