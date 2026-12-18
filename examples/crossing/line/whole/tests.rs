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
        let why = if body == FIT {
            "internal alignment requires entry inspection"
        } else {
            "unsupported register v0 in private leaf convention"
        };
        let refusal = t.run(LASER, &args, false);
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
    for (file, body, ok) in [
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
