//! @ref LLP 0049.019.003#test — compare independent schedules without
//! selecting them. None of the altered entries or images is executed.
use super::{LASER, Trial};
use std::process::Command;

const FIT: &str = include_str!("fit.lsrm");
const HIT: &str = include_str!("hit.lsrm");
const SPEC: &str = include_str!("../coral/line.lsrk");

fn setup() -> Option<Trial> {
    if laser_verify::find_lean_check_bin().is_none()
        || ["llvm-mc", "clang", "lean"].iter().any(|tool| {
            !Command::new(tool)
                .arg("--version")
                .env(
                    "ELAN_TOOLCHAIN",
                    include_str!("../../../../lean/LaserCheck/lean-toolchain").trim(),
                )
                .output()
                .is_ok_and(|o| o.status.success())
        })
    {
        let message = "whole entry tests need llvm-mc, clang, Lean and laser-lean-check";
        // An explicitly configured proof run must never count missing
        // prerequisites as successful entry coverage.
        assert!(std::env::var_os("LASER_LEAN_CHECK").is_none(), "{message}");
        use std::io::Write;
        writeln!(std::io::stderr(), "SKIPPED: {message}").unwrap();
        return None;
    }
    let t = Trial::new("whole-entry");
    t.write("line.lsrk", SPEC);
    Some(t)
}

fn inspect(t: &Trial, body: &str, ok: bool, extra: &[&str]) -> String {
    t.write("body.lsrm", body);
    let mut args = vec!["query", "entry", "line.lsrk", "body.lsrm", "--json"];
    args.extend_from_slice(extra);
    t.run(LASER, &args, ok)
}

#[test]
fn compare_both_intervals_without_selection() {
    let Some(t) = setup() else { return };
    t.write("control.S", include_str!("../gold/asm.S"));
    t.write("main.c", "int main(void) {return 0;}");
    t.run("clang", &["main.c", "control.S", "-o", "control"], true);
    let link = [
        "--symbol-prefix",
        "gold_",
        "--require-linked-entries",
        "control",
    ];
    for (body, needle) in [(FIT, "\"bytes\":32"), (HIT, "\"min\":11,\"max\":28")] {
        let s = inspect(&t, body, true, &link);
        for item in [
            needle,
            "\"proved\":false",
            "\"selectable\":false",
            "\"linked\":{",
            "\"x30\"",
        ] {
            assert!(s.contains(item), "{item}");
        }
        let args = [
            "build",
            "line.lsrk",
            "--release",
            "--prove-asm",
            "--machine-entry",
            "body.lsrm",
            "--emit-abi",
            "out",
            "--static-lib",
            "out/lib.a",
        ];
        // The public path checks module cardinality before parsing the
        // body. Exercise the original body refusal on its own export too.
        let early = t.run(LASER, &args, false);
        assert!(early.contains("expected one K function"), "{early}");
        assert!(!t.0.join("out").exists());
        let (fit, hit) = SPEC.split_once("\n// Find the first end").unwrap();
        t.write(
            "line.lsrk",
            if body == FIT {
                fit
            } else {
                hit.split_once('\n').unwrap().1
            },
        );
        let why = if body == FIT {
            "internal alignment requires entry inspection"
        } else {
            "unsupported register v0 in private leaf convention"
        };
        let refusal = t.run(LASER, &args, false);
        t.write("line.lsrk", SPEC);
        assert!(refusal.contains(why), "{refusal}");
        assert!(!t.0.join("out").exists());
    }
    let changed = include_str!("fit-registers.lsrm");
    inspect(&t, changed, true, &[]);
    assert!(inspect(&t, changed, false, &link).contains("word 68"));
    let schedule = include_str!("fit-schedule.lsrm");
    inspect(&t, schedule, true, &[]);
    assert!(inspect(&t, schedule, false, &link).contains("word 32"));
}

#[test]
fn declarations_cannot_invent_dispatch_edges() {
    let Some(t) = setup() else { return };
    for (from, to) in [
        ("Lstep19, Lstep18", "Lstep18"),
        ("Lfound-448", "Lfound-444"),
        ("#2, ls", "#0, ls"),
        ("cmp w2, #8", "cmp w2, #4"),
        ("#256, lsl", "#512, lsl"),
        ("clz w6, w2", "clz w6, w1"),
        ("sub x5, x0, #32", "mov x10, #0"),
        ("cmp w2, #8", "mov w2, #8\n\t\tcmp w2, #8"),
        ("br x10,", "br x10, Lshort,"),
    ] {
        let src = HIT.replacen(from, to, 1);
        assert_ne!(src, HIT);
        let log = inspect(&t, &src, false, &[]);
        assert!(
            log.contains("dispatch") || log.contains("unreachable"),
            "{from} {log}"
        );
    }
}

#[test]
fn widen_dispatch_range_after_a_short_predecessor() {
    let Some(t) = setup() else { return };
    for cc in ["lo", "hs"] {
        let body=HIT.replace("adr x10",&format!("cmp w2, #16\n        b.{cc} Ldispatch\n        nop\n    Ldispatch:\n        adr x10"));
        let log = inspect(&t, &body, true, &[]);
        assert!(log.contains("\"min\":11,\"max\":28"));
    }
    let only_one = HIT.replace("cmp w1,", "mov w2, #8\n        cmp w1,");
    assert!(inspect(&t, &only_one, false, &[]).contains("dispatch"));
}

#[test]
fn track_aliases_permissions_and_dirty_high_halves() {
    let Some(t) = setup() else { return };
    for (from, to, why) in [
        ("cmp w3,", "mov x19, #1\n\t\tcmp w3,", "clobber x19"),
        ("cmp w3,", "clz w6, w19\n\t\tcmp w3,", "preserved register"),
        ("mov x8, #0", "mov v31.d[0], x4", "undefined"),
        ("x2, w4, uxtw", "x2, x4, lsl", "upper bits"),
        ("x16, w5, uxtw", "x16, x5", "upper bits"),
        ("str x8, [x6]", "str w8, [x6]", "result store"),
        ("str x8, [x6]", "str x8, [x0]", "read-only"),
        ("x16, v0", "v0", "clobber x16"),
        ("v31, nzcv", "v31, x17, nzcv", "unused clobbers"),
        ("cmp w3,", "b.eq Lbadfit\n\t\tcmp w3,", "undefined"),
        ("cmp w3,", ".long 0\n\t\tcmp w3,", "unsupported"),
    ] {
        let src = FIT.replacen(from, to, 1);
        assert_ne!(src, FIT);
        let log = inspect(&t, &src, false, &[]);
        assert!(log.contains(why), "{from} {to} {log}");
    }
    inspect(
        &t,
        &HIT.replace("[x0,x7,lsl #2]", "[x0,w7,uxtw #2]"),
        true,
        &[],
    );
}

#[test]
fn joins_forget_write_authority() {
    let Some(t) = setup() else { return };
    let code = "machine arm64 fit abi align 32:
    clobber x0, x7
    entry:
        mov x7, x2
        cbz w1, write
        mov x7, x0
    write:
        str w4, [x7]
        mov x0, #0
        str x0, [x6]
        ret";
    assert!(inspect(&t, code, false, &[]).contains("inconsistent x7"));
    inspect(&t, &code.replace("x7, x0", "x7, x2"), true, &[]);
    let bad = code.replace("x7, x0", "x7, x2").replace("str x0", "str x4");
    assert!(inspect(&t, &bad, false, &[]).contains("upper bits"));
    inspect(
        &t,
        &bad.replace("str x4", "mov w4, w4\n        str x4")
            .replace("x0, x7", "x0, x4, x7"),
        true,
        &[],
    );
}

#[test]
fn a_legal_destination_can_have_the_wrong_value() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/branched/pick.lsrk"));
    let named = include_str!("edges/direct.lsrm")
        .replace("w2", "parity")
        .replace("\tentry:", "\tbind parity=w2\n\tentry:")
        .replace(
            "\t\tmov parity, #1",
            "\t\tcomptime for bit in 1..>0:\n\t\t\tmov parity,#(bit)",
        );
    // @ref LLP 0049.019.005#decision-experiment — a helper remains
    // subject to the ordinary build's proof and selection checks.
    let extracted = include_str!("edges/direct.lsrm")
        .replace(
            "\tentry:",
            "\tinline fn low(out bit:w,value:w):\n\t\tmov bit,#1\n\t\tand bit,value,bit\n\tentry:",
        )
        .replace(
            "mov w2, #1\n\t\tand w2, w0, w2",
            "low(out bit: w2,value: w0)",
        );
    assert!(extracted.contains("low(out bit: w2"));
    let carried = extracted
        .replace(
            "inline fn low(out bit:w,value:w):\n\t\tmov bit,#1",
            "inline fn one(out bit:w):\n\t\tmov bit,#1\n\tinline fn low(edit bit:w,value:w):",
        )
        .replace(
            "low(out bit: w2,value: w0)",
            "let mask=one(out bit: w2).bit\n\t\tlow(edit bit: mask,value: w0)",
        );
    let direct = include_str!("edges/direct.lsrm").replace(
        "mov w2, #1\n\t\tand w2, w0, w2\n\t\tcbnz w2, odd",
        "let mask=mov w2,#1\n\t\tlet bit=and w2,w0,mask\n\t\tcbnz bit,odd",
    );
    assert!(direct.contains("let bit="));
    let impersonator = direct.replace("and w2,w0,mask", "and mask,w0,w2");
    assert!(inspect(&t, &impersonator, false, &[]).contains("explicit input"));
    let dropped = carried.replace("edit bit: mask", "edit bit: w2");
    assert!(inspect(&t, &dropped, false, &[]).contains("unused inline result mask"));
    let stale = carried.replace("low(edit bit: mask", "mov x2,#1\n\t\tlow(edit bit: mask");
    assert!(inspect(&t, &stale, false, &[]).contains("stale inline result mask"));
    let failed = t.run(
        LASER,
        &[
            "build",
            "line.lsrk",
            "--release",
            "--prove-asm",
            "--machine-entry",
            "body.lsrm",
            "--emit-abi",
            "bad",
            "--static-lib",
            "bad/lib.a",
        ],
        false,
    );
    assert!(failed.contains("stale inline result mask"), "{failed}");
    assert!(!t.0.join("bad/lib.a").exists());
    let wrong = extracted.replace("mov bit,#1", "mov bit,#2");
    for (file, body, ok) in [
        ("direct", direct.as_str(), true),
        ("carried", carried.as_str(), true),
        ("extracted", extracted.as_str(), true),
        ("stale", wrong.as_str(), false),
        ("named", named.as_str(), true),
        ("correct", include_str!("edges/direct.lsrm"), true),
        ("wrong", include_str!("edges/inverted.lsrm"), false),
    ] {
        let description = inspect(&t, body, true, &[]);
        assert!(description.contains("\"proved\":false"));
        let lib = format!("{file}/lib.a");
        let result = t.run(
            LASER,
            &[
                "build",
                "line.lsrk",
                "--release",
                "--prove-asm",
                "--machine-entry",
                "body.lsrm",
                "--emit-abi",
                file,
                "--static-lib",
                &lib,
            ],
            ok,
        );
        assert_eq!(t.0.join(&lib).exists(), ok);
        if !ok {
            assert!(result.contains("machine entry rejected"), "{result}")
        }
    }
}

#[test]
fn symbolic_layout_reproduces_the_complete_linked_search() {
    let Some(t) = setup() else { return };
    t.write("control.S", include_str!("../gold/asm.S"));
    t.write("main.c", "int main(void) {return 0;}");
    t.run("clang", &["main.c", "control.S", "-o", "control"], true);
    let link = [
        "--symbol-prefix",
        "gold_",
        "--require-linked-entries",
        "control",
    ];
    let compact = include_str!("hit-blocks.lsrm");
    let extracted = inspect(&t, include_str!("hit-inline.lsrm"), true, &link);
    assert_eq!(extracted.matches("\"name\":\"halve\"").count(), 68);
    assert_eq!(extracted.matches("\"name\":\"choose\"").count(), 36);
    assert_eq!(
        extracted
            .matches(r#""name":"stop","argument":"end","register":"w8""#)
            .count(),
        17
    );
    assert_eq!(extracted.matches("\"connections\":").count(), 18);
    let jump = include_str!("hit-inline.lsrm").replace("br jump,", "mov x10,#0\n\t\tbr jump,");
    assert!(inspect(&t, &jump, false, &[]).contains("dispatch"));
    let lost = include_str!("hit-inline.lsrm").replace("end: stop", "end: last");
    assert!(inspect(&t, &lost, false, &[]).contains("unused inline result stop"));
    assert!(extracted.contains(r#""iteration":19,"inline":[{"name":"halve","call":"#));
    let result = inspect(&t, compact, true, &link);
    for k in 3..=19 {
        assert_eq!(result.matches(&format!("\"iteration\":{k},")).count(), 4);
    }
    let proof = || {
        t.run(
            LASER,
            &["query", "entry", "line.lsrk", "body.lsrm", "--proof-input"],
            true,
        )
    };
    let first = proof();
    t.write("body.lsrm", HIT);
    assert_eq!(first, proof());
    for (key, change, why) in [
        ("step[*]", "step[18]", "dispatch"),
        ("step[*]", "step[*],step[10]", "duplicate dispatch"),
        (
            "ldur end,[next",
            "nop\n\t\t\t\tldur end,[next",
            "nonuniform",
        ),
        ("\tLfound:", "\tnop\n\tLfound:", "nonuniform"),
        (
            "cmp end,position\n\t\t\tcsel",
            "nop\n\t\t\tcmp end,position\n\t\t\tcsel",
            "power of two",
        ),
        ("#(4<<k)", "#((4<<k)+1)", "iteration 19"),
        ("target=x10", "target=w10", "caller integer register"),
        ("28*stride(step,Lfound)", "2147483649", "displacement"),
    ] {
        let variant = compact.replace(key, change);
        assert_ne!(variant, compact);
        let msg = inspect(&t, &variant, false, &[]);
        assert!(msg.contains(why), "{key} -> {change}: {msg}");
    }
}

// @ref LLP 0049.019.004#revision — the low-bit bound is an obligation.
// Both spellings use the same machine bodies and the same proof checker.
#[test]
fn result_refinement_survives_different_control_flow() {
    let Some(t) = setup() else { return };
    for spec in [
        include_str!("edges/pick.lsrk"),
        include_str!("edges/branched/pick.lsrk"),
    ] {
        t.write("line.lsrk", spec);
        for body in [
            include_str!("edges/direct.lsrm"),
            include_str!("edges/choose.lsrm"),
            include_str!("edges/join.lsrm"),
            include_str!("edges/mask.lsrm"),
            include_str!("edges/frozen/trial.lsrm"),
        ] {
            let report = inspect(&t, body, true, &["--refine-bits", "2"]);
            assert!(report.contains("\"all_u32_inputs\":true"));
            assert!(report.contains("\"selectable\":false"));
        }
    }
}

#[test]
fn legal_edges_do_not_authorize_wrong_results_or_missing_bits() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/pick.lsrk"));
    let reversed = include_str!("edges/choose.lsrm").replace("x4, eq", "x4, ne");
    let swapped = include_str!("edges/join.lsrm").replace("cbz ", "cbnz ");
    for (body, bits) in [
        (include_str!("edges/inverted.lsrm"), "1"),
        (reversed.as_str(), "1"),
        (swapped.as_str(), "1"),
        (include_str!("edges/frozen/wrong.lsrm"), "2"),
        (include_str!("edges/frozen/trial.lsrm"), "1"),
        (include_str!("edges/direct.lsrm"), "0"),
    ] {
        let info = inspect(&t, body, true, &[]);
        assert!(info.contains("\"scalar_model_refinement\":null"));
        let msg = inspect(&t, body, false, &["--refine-bits", bits]);
        assert!(
            msg.contains(if bits == "0" {
                "expected --refine-bits"
            } else {
                "agrees mask actual expected"
            }),
            "{msg}"
        );
    }
    t.write(
        "line.lsrk",
        &include_str!("edges/pick.lsrk").replace("value&1", "value"),
    );
    let why = inspect(
        &t,
        include_str!("edges/direct.lsrm"),
        false,
        &["--refine-bits", "1"],
    );
    assert!(why.contains("agrees mask actual expected"), "{why}");
}

#[test]
fn address_provenance_and_entry_labels_are_obligations() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/pick.lsrk"));
    let mask = include_str!("edges/mask.lsrm");
    let copy = mask
        .replace("x0, x2, x3", "x0, x2, x3, x4")
        .replace("br x3,", "mov x4, x3\n\t\tbr x4,");
    inspect(&t, &copy, true, &["--refine-bits", "1"]);
    for (old, new) in [
        ("lsl #2", "lsl #1"),
        ("even, odd", "even"),
        ("even, odd", "even, odd, finish"),
        ("adr x3, even", "adr x3, even+4"),
        ("adr x3, even", "adr x3, even\n\t\tmov w3,#1"),
        ("w0, w2", "w0, w0"),
        ("mov w2, #1", "mov x2,#4294967296"),
        ("br x3,", "mov w3,#0\n\t\tbr x3,"),
    ] {
        let body = mask.replace(old, new);
        assert_ne!(body, mask);
        inspect(&t, &body, false, &[]);
    }
}

#[test]
fn a_symbolic_address_preserves_repeated_definitions() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/pick.lsrk"));
    let repeated = include_str!("edges/repeated.lsrm");
    let over = inspect(&t, repeated, false, &[]);
    assert!(over.contains("dispatch reaches words [6, 7, 8]"), "{over}");
    let verified = inspect(&t, repeated, true, &["--refine-bits", "1"]);
    assert!(verified.contains("\"checked_by\":\"scalar_model_refinement\""));
    assert!(verified.contains("\"dispatch_conditional_blake3\":null"));
    // One legal destination is removed. Even if independently reachable
    // by fallthrough, it must not be a possible undeclared jump.
    let missing = repeated
        .replace("even,odd", "even")
        .replace("b finish", "cbz w2,finish");
    let changed = repeated.replace(
        "add x3,x3,x2,lsl #2",
        "add x3,x3,x2,lsl #2\n\t\t\tmov w2,#0",
    );
    for bad in [missing, changed] {
        let msg = inspect(&t, &bad, false, &["--refine-bits", "1"]);
        assert!(msg.contains("agrees mask actual expected"), "{msg}");
    }
}

#[test]
fn replay_checks_both_arms_and_physical_registers_without_rust() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/pick.lsrk"));
    let cert = |s: &str, more: &[&str]| {
        t.write("body.lsrm", s);
        let mut args = vec!["query", "entry", "line.lsrk", "body.lsrm", "--proof-input"];
        args.extend_from_slice(more);
        t.run(LASER, &args, true)
    };
    let refuse = |input: String, why: &str| {
        t.write("changed.lean", &input);
        let o = Command::new("lean")
            .current_dir(&t.0)
            .env(
                "ELAN_TOOLCHAIN",
                include_str!("../../../../lean/LaserCheck/lean-toolchain").trim(),
            )
            .args(["-j2", "-DwarningAsError=true", "changed.lean"])
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&o.stdout);
        assert!(
            !o.status.success() && log.contains(why) && log.contains("is false"),
            "{log}"
        );
    };
    let input = cert(include_str!("edges/choose.lsrm"), &[]);
    refuse(
        input.replace(", ⟨3, [.choose 5 false]⟩", ""),
        "Jump.inputs flow words jump6",
    );
    refuse(
        input.replace("([3], 0)", "([3], 8)"),
        "Jump.inputs flow words jump6",
    );
    refuse(
        input.replace(
            "def labels : List Nat := [0, 7, 8,",
            "def labels : List Nat := [0, 7,",
        ),
        "Jump.ok words labels jump6",
    );
    let code = "machine arm64 pick abi align 32:
    clobber x0,x2,x3,x4
    entry:
        mov w2,#1
        and w2,w0,w2
        mov x4,x2
        mov x3,x4
        str w3,[x1]
        mov w0,#0
        ret";
    let input = cert(code, &["--refine-bits", "1"]);
    // Replace the intermediate with XZR, then LR. Neither is a local.
    for reg in [31u32, 30] {
        let pair = |r: u32| format!("{}, {}", 0xaa0203e0u32 + r, 0xaa0003e3u32 + (r << 16));
        refuse(
            input.replace(&pair(4), &pair(reg)),
            "agrees mask actual expected",
        );
    }
}

#[path = "proof/replay.rs"]
mod proof;

// @ref LLP 0049.019.005#check-both-uses
#[test]
fn inline_results_cover_every_path_and_both_views() {
    let Some(t) = setup() else { return };
    let body = include_str!("fit-inline.lsrm");
    let report = inspect(&t, body, true, &[]);
    assert!(report.contains(r#""name":"half","argument":"prior","register":"x12","output":"d""#));
    assert!(
        report.contains(r#""name":"bias","argument":"register 2","register":"w12","output":"d""#)
    );
    assert_eq!(report.matches(r#""producer_exit":46"#).count(), 2);
    let spaced = body
        .replace("let bias=half.w", "let bias = half .w")
        .replace("x12).d", "x12) .d");
    inspect(&t, &spaced, true, &[]);
    assert!(
        inspect(&t, &body.replace("edit d: x12", "edit d: x19"), false, &[])
            .contains("invalid register argument x19")
    );
    for (from, to, why) in [
        ("prior: half", "prior: x8", "unused inline result half"),
        (
            "dup v28.4s,bias",
            "dup v28.4s,w8",
            "unused inline result bias",
        ),
        (
            "dup v28.4s,bias",
            "dup v28.4s,w12",
            "unused inline result bias",
        ),
        ("dup v28.4s,bias", "dup v28.4s,half", "already consumed"),
        ("prior: half", "prior: bias", "expected x register"),
        (
            "let bias=half.w",
            "let bias=half.w\n\t\tlet extra=half.w",
            "unviewed x result",
        ),
        (
            "let bias=half.w",
            "let bias=half.w\n\t\tlet extra=bias.w",
            "unviewed x result",
        ),
        (
            "let bias=half.w",
            "let bias=half.w\n\t\tmov w12,#0",
            "overwritten register",
        ),
        (
            "dup v29.4s, w8",
            "dup v29.4s, w8\n\t\tmov x12,#1",
            "overwritten register",
        ),
        (
            "dup v29.4s, w8",
            "dup v29.4s, w8\n\t\tcbz w5,join\n\t\tmov w12,#1\n\tjoin:",
            "overwritten register",
        ),
        (
            "dup v28.4s,bias",
            "again:\n\t\tdup v28.4s,bias\n\t\tcbnz w5,again",
            "repeated consumer",
        ),
    ] {
        let reply = inspect(&t, &body.replace(from, to), false, &[]);
        assert!(reply.contains(why), "{to} {reply}");
    }
    let around = body
        .replace("let half=", "again:\n\t\tlet half=")
        .replace("let bias=half.w", "let bias=half.w\n\t\tcbz w5,again");
    inspect(&t, &around, true, &[]);
    let alone = body.replace(
        "let bias=half.w",
        "let bias=half.w\n\twait:\n\t\tcbz w5,wait",
    );
    inspect(&t, &alone, true, &[]);
    let reassign = body
        .replace("x12", "tmp")
        .replace("x11", "x12")
        .replace("tmp", "x11")
        .replace("w12", "tmp")
        .replace("w11", "w12")
        .replace("tmp", "w11");
    let changed = inspect(&t, &reassign, true, &[]);
    assert!(changed.contains(r#""argument":"prior","register":"x11""#));
    assert!(changed.contains(r#""argument":"register 2","register":"w11""#));
    // A write to one vector lane kills the pending vector result.
    let vector = body
        .replace(
            "\tentry:",
            "\tinline fn plus(edit x:v,y:v):\n\t\tadd x.4s,x.4s,y.4s\n\tentry:",
        )
        .replace(
            "trn1 v0.4s, v0.4s, v4.4s",
            "let extra=trn1 v0.4s, v0.4s, v4.4s",
        )
        .replace("add v0.4s, v0.4s, v4.4s", "plus(edit x: v4,y: extra)");
    inspect(&t, &vector, true, &[]);
    let clobber = vector.replace("plus(edit x: v4", "mov v0.s[0],w8\n\t\tplus(edit x: v4");
    assert!(inspect(&t, &clobber, false, &[]).contains("overwritten register"));
    // Post-indexed memory updates the base without naming it as Rd.
    let pointer = body
        .replace(
            "\tentry:",
            concat!(
                "\tinline fn advance(edit ptr:x):\n\t\tadd ptr,ptr,#4\n",
                "\tinline fn read(out val:w,ptr:x):\n\t\tldr val,[ptr]\n\tentry:"
            ),
        )
        .replace(
            "ldr w9, [x0], #4",
            "let p=advance(edit ptr: x0).ptr\n\t\tread(out val: w9,ptr: p)",
        );
    inspect(&t, &pointer, true, &[]);
    let wb = pointer.replace("read(out val: w9", "ldr w9,[x0],#4\n\t\tread(out val: w9");
    assert!(inspect(&t, &wb, false, &[]).contains("overwritten register"));
}

#[test]
fn inline_results_follow_computed_destinations() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/branched/pick.lsrk"));
    let program = "machine arm64 pick abi align 32:
    clobber x0,x2,x3
    inline fn one(out y:w):
        mov y,#1
    inline fn save(stores p:x,y:w):
        str y,[p]
    entry:
        mov w2,#1
        and w2,w0,w2
        adr x3,first
        add x3,x3,x2,lsl #2
        let value=one(out y: w2).y
        br x3,first,last
    first:
        mov w0,#0
    last:
        save(stores p: x1,y: value)
        mov w0,#0
        ret";
    inspect(&t, program, true, &[]);
    let bypass = program
        .replace("        let value=one(out y: w2).y\n", "")
        .replace(
            "first:\n        mov w0,#0",
            "first:\n        let value=one(out y: w2).y",
        );
    let refusal = inspect(&t, &bypass, false, &[]);
    assert!(refusal.contains("stale inline result value"), "{refusal}");
}

// @ref LLP 0049.019.005#revision-for-direct-operands
#[test]
fn inline_operands_cannot_change_roles_or_escape_a_loop() {
    let Some(t) = setup() else { return };
    let body = include_str!("fit-inline.lsrm");
    let good = inspect(&t, body, true, &[]);
    assert_eq!(good.matches("\"reusable\":true").count(), 4);
    assert_eq!(good.matches("\"connections\":").count(), 6);
    for i in 4..8 {
        assert!(good.contains(&format!(r#""iteration":{i},"inline":[{{"name":"scatter""#)));
    }
    let stale = body.replace("dup mask.4s,bytes", "").replace(
        "let reusable mask=",
        "dup v31.4s,w1\n\t\tlet reusable mask=",
    );
    assert!(inspect(&t, &stale, false, &[]).contains("output before definition"));
    let call = "scatter(edit sums: v[i],mask: mask)";
    for (from, to, why) in [
        ("dup mask.4s,bytes", "", "undefined or inconsistent v31"),
        (
            "mov mask.d[0],ones",
            "let partial=mov mask.d[0],ones",
            "partial instruction",
        ),
        (
            "mov mask.d[0],ones",
            "let partial=fmov mask.d[1],ones",
            "partial instruction",
        ),
        // No backedge can establish a connection on an unreachable cycle.
        (
            "\tLbig:",
            "\t\tb Lsmall\n\tLbig:",
            "unreachable instruction",
        ),
        ("let reusable mask", "let mask", "not reusable"),
        ("4..<8", "28..<32", "overlapping inline register"),
        ("4..<8", "32..<33", "invalid indexed register"),
        ("4..<8", "8..<9", "invalid register argument"),
        (
            "b.hs Lbig",
            "mov v31.s[0],w7\n\t\tb.hs Lbig",
            "overwritten register",
        ),
        (
            "b.hs Lbig",
            "addp d31,v4.2d\n\t\tb.hs Lbig",
            "overwritten register",
        ),
        (
            "b.hs Lbig",
            "cbz w5,skip\n\t\tmov v31.s[0],w7\n\tskip:\n\t\tb.hs Lbig",
            "overwritten register",
        ),
        (
            call,
            "comptime if i<7:\n\t\t\t\tscatter(edit sums: v[i],mask: mask)\n\t\t\telse:\n\t\t\t\tscatter(edit sums: v[i],mask: v31)",
            "missing expanded use",
        ),
        (
            call,
            "scatter(edit sums: v[i],mask: mask)\n\t\t\tscatter(edit sums: v[i],mask: mask)",
            "expected one use",
        ),
        (
            call,
            "scatter(edit sums: v[i],mask: mask)\n\t\t\tmov v31.s[0],w7",
            "overwritten register",
        ),
    ] {
        let altered = body.replace(from, to);
        assert_ne!(altered, body);
        let msg = inspect(&t, &altered, false, &[]);
        assert!(msg.contains(why), "{to} {msg}");
    }
    // This consumer would overwrite its own input on a returning edge.
    // When the producer executes again on that edge, it refreshes it.
    let simple = body.replace(
        "\t\tcomptime for i in 4..<8:\n\t\t\tscatter(edit sums: v[i],mask: mask)",
        "\t\tscatter(edit sums: mask,mask: v4)",
    );
    let refusal = inspect(&t, &simple, false, &[]);
    assert!(refusal.contains("overwritten register"), "{refusal}");
    let fresh = simple
        .replace(
            "\t\tlet reusable mask=",
            "\trefresh:\n\t\tlet reusable mask=",
        )
        .replace("b.hs Lbig", "b.hs refresh");
    inspect(&t, &fresh, true, &[]);
    // The first output of a pair is an eligible producer. Neither
    // destination can stand in for an input.
    let pair = body.replace("ldp q0, q1", "let data=ldp q0, q1");
    assert!(
        inspect(&t, &pair.replace("stp q0, q1", "stp data, q1"), false, &[])
            .contains("overwritten register")
    );
    let immediate = body.replace(
        "ldp w9, w10, [x0, #32]",
        "let value=ldp w9, w10, [x0, #32]\n\t\tadd w9,value,#0",
    );
    inspect(&t, &immediate, true, &[]);
    for bad in ["ldp data, q3", "ldp q2, data"] {
        assert!(
            inspect(&t, &pair.replace("ldp q2, q3", bad), false, &[]).contains("explicit input")
        );
    }
    let words = body
        .replace("ldp w9, w10, [x0, #32]", "let val=ldp w9, w10, [x0, #32]")
        .replace("stp w9, w10, [x3, #32]", "stp val, w10, [x3, #32]");
    // The prefix edits the loaded value before the store.
    assert!(inspect(&t, &words, false, &[]).contains("overwritten register"));
    let lanes = body
        .replace(
            "trn1 v0.4s, v0.4s, v4.4s",
            "let packed=trn1 v0.4s,v0.4s,v4.4s",
        )
        .replace("add v0.4s, v0.4s, v4.4s", "add v0.4s,packed.4s,v4.4s");
    inspect(&t, &lanes, true, &[]);
    let search = include_str!("hit-inline.lsrm");
    let lost = search.replace("let stop=ldur", "ldur");
    assert!(inspect(&t, &lost, false, &[]).contains("unknown register argument stop"));
    let stale = search.replace("br jump,", "mov x10,x10\n\t\tbr jump,");
    let log = inspect(&t, &stale, false, &[]);
    assert!(log.contains("overwritten register"), "{log}");
}

// @ref LLP 0049.017.010.002#physical-order-of-continuations
#[test]
fn earlier_exit_distinguishes_selection_inspection_and_refinement() {
    let Some(t) = setup() else { return };
    t.write("line.lsrk", include_str!("edges/branched/pick.lsrk"));
    let body = "machine arm64 pick abi align 32:
    clobber x0,x2
    inline fn choose(bit:w,odd:label):
        cbnz bit,odd
    entry:
        b decide
    one:
        mov w0,#1
    end:
        str w0,[x1]
        mov w0,#0
        ret
    decide:
        mov w2,#1
        and w2,w0,w2
        choose(bit: w2,odd: one)
        mov w0,#0
        b end";
    let select = |ok| {
        let report = t.run(
            LASER,
            &[
                "build",
                "line.lsrk",
                "--release",
                "--prove-asm",
                "--machine-entry",
                "body.lsrm",
                "--emit-abi",
                "selected",
                "--static-lib",
                "selected/lib.a",
                "--json",
            ],
            ok,
        );
        assert_eq!(t.0.join("selected").exists(), ok);
        report
    };
    let cycle = body
        .replace("odd: one", "odd: decide")
        .replace("b end", "b one");
    let raw = inspect(&t, &cycle, true, &[]);
    assert!(raw.contains(r#""proved":false,"selectable":false"#));
    assert!(select(false).contains("cycle in public entry"));

    let report = inspect(&t, body, true, &[]);
    assert!(report.contains(r#""proved":false,"selectable":false"#));
    let words = report
        .split_once(r#""words":"#)
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let built = select(true);
    assert!(built.contains(&format!(r#""words":{words}]"#)), "{built}");
    let error = inspect(&t, body, false, &["--refine-bits", "1"]);
    assert!(
        error.contains("at most 64 words and forward edges"),
        "{error}"
    );
}
