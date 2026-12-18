//! @ref LLP 0049.019.004#one-proof-for-generated-blocks
//! @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
//! @ref LLP 0049.019.004#name-facts-in-the-source
//! @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
//! Inspect independently assembled schedules. Never run either image.
use super::{LASER, SPEC, Trial, setup};

#[path = "../../../audio/willow/clear/tests.rs"]
mod clear;

const NAMES: &str = include_str!("../../../entry/Names.lean");
const BODY: &str = include_str!("../hit-blocks.lsrm");
const CONTROL: &str = include_str!("../../gold/asm.S");
const TOOLCHAIN: &str = include_str!("../../../../../lean/LaserCheck/lean-toolchain");

fn compile(t: &Trial, name: &str, source: &str) -> String {
    let log = lean(t, name, source, true);
    for line in log.lines().filter(|l| l.contains("depends on axioms")) {
        for axiom in line
            .split_once('[')
            .unwrap()
            .1
            .trim_end_matches(']')
            .split(", ")
        {
            assert!(
                matches!(axiom, "propext" | "Classical.choice" | "Quot.sound"),
                "{line}"
            );
        }
    }
    log
}

fn lean(t: &Trial, name: &str, source: &str, success: bool) -> String {
    let file = format!("{name}.lean");
    t.write(&file, source);
    t.run(
        "env",
        &[
            &format!("ELAN_TOOLCHAIN={}", TOOLCHAIN.trim()),
            "LEAN_PATH=.",
            "lean",
            "-j2",
            "-DwarningAsError=true",
            "-o",
            &format!("{name}.olean"),
            &file,
        ],
        success,
    )
}

// The same full proof must succeed on the reference program. For a
// mutation, insist that the first error be inside the intended theorem.
// Each case also reduces a concrete disagreement in the kernel.
fn reject_at(t: &Trial, file: &str, proof: &str, obligation: &str) {
    let log = lean(t, file, proof, false);
    let diagnostic = log
        .lines()
        .find(|line| line.contains(": error"))
        .expect("Lean error");
    let line: usize = diagnostic
        .strip_prefix(&format!("{file}.lean:"))
        .and_then(|s| s.split(':').next())
        .and_then(|s| s.parse().ok())
        .unwrap_or_default();
    let name = proof
        .lines()
        .take(line)
        .filter_map(|s| s.strip_prefix("theorem "))
        .last()
        .and_then(|s| s.split_whitespace().next());
    assert_eq!(name, Some(obligation), "{diagnostic}");
    let expected = match obligation {
        "accept" => "Insufficient number of fields for `⟨...⟩` constructor: Constructor `Eq.refl`",
        "fit" => "Invalid `⟨...⟩` notation: The expected type `False`",
        "source" | "iteration" => "Application type mismatch",
        "exit" => "unsolved goals",
        _ => panic!("missing diagnostic for {obligation}"),
    };
    assert!(diagnostic.contains(expected), "{diagnostic}");
}

fn link(t: &Trial, control: &str) {
    t.write("control.S", control);
    t.write("main.c", "int main(void) {return 0;}");
    t.run("clang", &["main.c", "control.S", "-o", "control"], true);
}

fn image(t: &Trial, body: &str, ok: bool) -> String {
    linked(t, body, ok, &["--also-source", "fit"])
}

fn linked(t: &Trial, body: &str, ok: bool, extra: &[&str]) -> String {
    t.write("body.lsrm", body);
    let mut args = vec![
        "query",
        "entry",
        "line.lsrk",
        "body.lsrm",
        "--symbol-prefix",
        "gold_",
        "--require-linked-entries",
        "control",
        "--proof-input",
        "--with-source",
    ];
    args.extend_from_slice(extra);
    t.run(LASER, &args, ok)
}

// @ref LLP 0049.019.005#adversarial-transfer
#[test]
fn inline_prefix_carries_the_first_result_and_rejects_a_stale_caller() {
    let Some(t) = setup() else { return };
    let body = include_str!("../fit-inline.lsrm");
    let theorem = include_str!("PrefixCall.lean");
    link(&t, CONTROL);
    compile(&t, "ArmBlock", include_str!("../../../entry/ArmBlock.lean"));
    let prepare = |input: &str| {
        compile(&t, "Image", input);
        let check = compile(&t, "PrefixCall", theorem);
        assert!(
            check.contains("'Line.Inline.exactSum' depends on axioms"),
            "{check}"
        );
    };
    let actual = linked(&t, body, true, &[]);
    assert_eq!(actual, linked(&t, super::FIT, true, &[]));
    prepare(&actual);
    let carry = include_str!("Carry.lean");
    let check = compile(&t, "Carry", carry);
    assert!(
        check.contains("'Line.Inline.carry' depends on axioms"),
        "{check}"
    );
    // @ref LLP 0049.019.005#check-both-uses — the specification of
    // each connection lives in the caller, independently of the image.
    let broadcast = include_str!("Broadcast.lean");
    let log = compile(&t, "Broadcast", broadcast);
    assert!(
        log.contains("'Line.Inline.broadcast' depends on axioms"),
        "{log}"
    );
    // @ref LLP 0049.019.005#revision-for-direct-operands — stable
    // registers alone cannot establish the bytes of a mask.
    compile(&t, "Frame", include_str!("../../../entry/Frame.lean"));
    let mask = include_str!("Mask.lean");
    let checked = compile(&t, "Mask", mask);
    for theorem in ["pattern", "scatter", "reuse"] {
        assert!(
            checked.contains(&format!("'Line.Mask.{theorem}' depends on axioms")),
            "{checked}"
        );
    }
    let wrong = body.replace("#0x0302", "#0x0303");
    assert!(linked(&t, &wrong, false, &[]).contains("differs at word 13"));
    link(&t, &CONTROL.replace("#0x0302", "#0x0303"));
    compile(&t, "Image", &linked(&t, &wrong, true, &[]));
    let refusal = lean(&t, "Mask", mask, false);
    assert!(
        refusal.contains("decide") && refusal.contains("false"),
        "{refusal}"
    );
    link(&t, CONTROL);
    // Even with the explicit connection removed, the decoded frame
    // proof refuses a clobber after the final table use on a backedge.
    let clobber = body
        .replace("let reusable mask=pattern", "pattern")
        .replace("out mask: v31).mask", "out mask: v31)")
        .replace("v[i],mask: mask", "v[i],mask: v31")
        .replace("dup v7.4s, v2.s[3]", "dup v31.4s, v2.s[3]");
    assert!(linked(&t, &clobber, false, &[]).contains("differs at word 73"));
    link(
        &t,
        &CONTROL.replace("dup v7.4s, v2.s[3]", "dup v31.4s, v2.s[3]"),
    );
    compile(&t, "Image", &linked(&t, &clobber, true, &[]));
    let refusal = lean(&t, "Mask", mask, false);
    assert!(
        refusal.contains("decide") && refusal.contains("false"),
        "{refusal}"
    );
    link(&t, CONTROL);
    let raw = body
        .replace("let half=prefix", "prefix")
        .replace("x12).d\n\t\tlet bias=half.w", "x12)")
        .replace("prior: half", "prior: x12")
        .replace("dup v28.4s,bias", "dup v28.4s,w12");
    assert_eq!(actual, linked(&t, &raw, true, &[]));
    let vector = raw.replace("dup v28.4s,w12", "dup v28.4s,w8");
    assert!(linked(&t, &vector, false, &[]).contains("differs at word 69"));
    link(&t, &CONTROL.replace("dup v28.4s, w12", "dup v28.4s, w8"));
    prepare(&linked(&t, &vector, true, &[]));
    compile(&t, "Carry", carry);
    let refusal = lean(&t, "Broadcast", broadcast, false);
    assert!(
        refusal.contains("decide") && refusal.contains("false"),
        "{refusal}"
    );
    link(&t, CONTROL);
    let stale = raw.replace("prior: x12", "prior: x8");
    assert!(linked(&t, &stale, false, &[]).contains("differs at word 47"));
    link(&t, &CONTROL.replace("add x4, x4, x12", "add x4, x4, x8"));
    prepare(&linked(&t, &stale, true, &[]));
    let refusal = lean(&t, "Carry", carry, false);
    assert!(
        refusal.contains("decide") && refusal.contains("false"),
        "{refusal}"
    );
    let counter = compile(&t, "Stale", include_str!("Stale.lean"));
    assert!(
        counter.contains("'Line.Inline.stale' depends on axioms"),
        "{counter}"
    );
}

#[test]
fn one_continuation_for_two_linked_searches() {
    let Some(t) = setup() else { return };
    // @ref LLP 0049.019.004#connect-the-portable-loop
    for (name, source) in [
        ("ArmBlock", include_str!("../../../entry/ArmBlock.lean")),
        ("Frame", include_str!("../../../entry/Frame.lean")),
        ("Prefix", include_str!("../Prefix.lean")),
        ("Window", include_str!("Window.lean")),
        ("Shape", include_str!("Shape.lean")),
        ("Dispatch", include_str!("Dispatch.lean")),
        ("Tail", include_str!("Tail.lean")),
        ("Tiny", include_str!("Tiny.lean")),
        ("Hit", include_str!("Hit.lean")),
    ] {
        compile(&t, name, source);
    }

    // Only independent loads move. LDUR still needs the new x7.
    let early = BODY
        .replace(
            "\t\t\tadd next,line,#(4<<k)\n\t\t\tcomptime if k>12:",
            "\t\t\tcomptime if k>12:\n\t\t\t\tadd next,line,#(4<<k)",
        )
        .replace(
            "ldr end,[line,#((4<<k)-4)]",
            "ldr end,[line,#((4<<k)-4)]\n\t\t\t\tadd next,line,#(4<<k)",
        );
    let assembly = CONTROL
        .replace(
            "    add x7, x0, #(4<<\\k)\n.if \\k > 12",
            ".if \\k > 12\n    add x7, x0, #(4<<\\k)",
        )
        .replace(
            "    ldr w8, [x0,#((4<<\\k)-4)]",
            "    ldr w8, [x0,#((4<<\\k)-4)]\n    add x7, x0, #(4<<\\k)",
        );
    link(&t, CONTROL);
    // @ref LLP 0049.019.005#decision-experiment — replay the extracted
    // search on exactly the image and portable program of the flat one.
    let ordinary = image(&t, include_str!("../hit-inline.lsrm"), true);
    assert_eq!(ordinary, image(&t, BODY, true));
    let single = linked(&t, super::FIT, true, &[]);
    let fit = single
        .split_once("def primary : Definition := ")
        .unwrap()
        .1
        .split_once("\ndef params")
        .unwrap()
        .0;
    assert!(ordinary.contains(&format!("def other0 : Definition := {fit}\ntheorem slots0")));
    assert!(image(&t, &early, false).contains("differs at word 46"));
    link(&t, &assembly);
    let changed = image(&t, &early, true);
    // This sum is bounded by twice the guarded maximum. Require the
    // very same proof under a different checked K expression.
    t.write("line.lsrk", &SPEC.replace("lo+((hi-lo)>>1)", "(lo+hi)>>1"));
    let average = image(&t, &early, true);
    assert_ne!(average, changed);
    // Change all local numbers after the new bindings, both iteration
    // lengths and the position of fit among the source companions.
    let extra = format!(
        "{SPEC}
@export_abi
pub fn extra(x:u32) -> u32:
  facets no_gc, fuel
  certify no_alloc
  return x
"
    )
    .replace("var width:u64", "let spare=line.len\n  var width:u64")
    .replace(
        "if used!=0: width=",
        "if used!=0:\n    let last=used-1\n    width=",
    )
    .replace("if count>=", "let remain=line.len\n    if count>=")
    .replace("var lo:u32", "let size=line.len\n  var lo:u32")
    .replace("let mid=", "let previous=hi\n    let mid=")
    .replace(
        "if line[mid]<=x:",
        "if line[mid]<=x:\n      let nextLo=mid+1",
    );
    t.write("line.lsrk", &extra);
    let shifted = linked(
        &t,
        &early,
        true,
        &["--also-source", "extra", "--also-source", "fit"],
    );
    t.write("line.lsrk", SPEC);
    for (input, order, shift) in [
        (ordinary, "near", false),
        (changed, "early", false),
        (average, "early", false),
        (shifted, "early", true),
    ] {
        compile(&t, "Image", &input);
        compile(&t, "Names", NAMES);
        compile(&t, "Bridge", include_str!("../../../entry/Bridge.lean"));
        let log = compile(&t, "Linked", include_str!("Linked.lean"));
        assert!(log.contains("'boundedHit' depends on axioms"), "{log}");
        let log = compile(&t, "Source", include_str!("Source.lean"));
        assert!(
            log.contains("'Line.Search.agreement' depends on axioms"),
            "{log}"
        );
        for (name, source) in [
            ("Effects", include_str!("../../../entry/Effects.lean")),
            ("Batch", include_str!("Batch.lean")),
            ("Advance", include_str!("Advance.lean")),
            ("Compose", include_str!("Compose.lean")),
            ("Trials", include_str!("Trials.lean")),
        ] {
            let log = compile(&t, name, source);
            if name == "Compose" {
                assert!(
                    log.contains("'Line.Edit.compose' depends on axioms"),
                    "{log}"
                );
            }
        }
        let cost = if shift {
            "153 ∧ Line.Edit.budget 10 = 107"
        } else {
            "110 ∧ Line.Edit.budget 10 = 94"
        };
        compile(
            &t,
            "Costs",
            &format!(
                "import Compose\nexample : Line.Search.budget = {cost} := by decide +kernel\n"
            ),
        );
        // Require the kernel to see the requested order at all ten sites.
        // Compare decoded words independently of labels and proof metadata.
        let schedule = format!(
            "\nexample : (List.range 10).all (fun j => matchesAt words (82-4*j) \
             (stepCode .{order} (2^(j+3)))) = true := by decide +kernel\n"
        );
        compile(
            &t,
            "Examples",
            &format!("{}{schedule}", include_str!("Examples.lean")),
        );
    }

    // The wrong slot still gives the right packed result on the growing
    // witness. A changed lower bound skips the first advance, even
    // though the loop still has the same name. Rebuild all premises.
    for (old, new, obligation, actual) in [
        (
            "line[count]",
            "line[count+1]",
            "accept",
            ".wrote 4104 5 (.wrote 4108 7 (.value (3*4294967296+7)))",
        ),
        (
            "0..<adv.len",
            "1..<adv.len",
            "fit",
            ".wrote 4100 7 (.value (2*4294967296+7))",
        ),
    ] {
        t.write("line.lsrk", &SPEC.replace(old, new));
        let moved = image(&t, &early, true);
        for (name, body) in [
            ("Image", moved.as_str()),
            ("Names", NAMES),
            ("Bridge", include_str!("../../../entry/Bridge.lean")),
            ("Linked", include_str!("Linked.lean")),
            ("Source", include_str!("Source.lean")),
            ("Effects", include_str!("../../../entry/Effects.lean")),
            ("Batch", include_str!("Batch.lean")),
        ] {
            compile(&t, name, body);
        }
        compile(
            &t,
            "BadEdit",
            &format!(
                r#"import Names
open Laser.Portable
def mem : Memory
  | 4096 => some 5 | 8192 => some 0 | 8196 => some 2 | 8200 => some 1 | _ => none
def args : Nat → Nat
  | 0 => 8192 | 1 => 3 | 2 => 4096 | 3 => 4 | 4 => 1 | 5 => 7 | _ => 0
def result := run mem 64 (initial args (companion "fit").params 0) (companion "fit").body
example : result = {actual} ∧
  result ≠ .wrote 4100 5 (.wrote 4104 7 (.value (3*4294967296+7))) := by decide +kernel
"#
            ),
        );
        reject_at(&t, "Advance", include_str!("Advance.lean"), obligation);
    }

    // An unused binding can still trap. Changing the guard also
    // admits an invalid probe. Both fail on an empty line.
    use laser_pilot::Val::{Int, Slice};
    for (original, replacement, at) in [
        (
            "var lo:u32",
            "let unused=line[used]\n  var lo:u32",
            "source",
        ),
        ("while lo<hi:", "while lo<=hi:", "exit"),
    ] {
        let trap = SPEC.replace(original, replacement);
        assert_eq!(
            pilot(&module(&trap), "hit", &mut [Slice(vec![]), Int(0), Int(0)]),
            ".stuck"
        );
        t.write("line.lsrk", &trap);
        let mut changed = image(&t, &early, true);
        changed.push_str(
            "
open Laser.Portable
example : run (fun _ => none) 100 (initial (fun _ => 0) params 0) program = .stuck :=
  by decide +kernel
",
        );
        compile(&t, "Image", &changed);
        compile(&t, "Names", NAMES);
        compile(&t, "Bridge", include_str!("../../../entry/Bridge.lean"));
        compile(&t, "Linked", include_str!("Linked.lean"));
        reject_at(&t, "Trapping", include_str!("Source.lean"), at);
    }

    // Same image, different semantics. In particular a successful
    // machine-only proof cannot establish agreement by itself.
    t.write("line.lsrk", &SPEC.replace("line[mid]<=x", "line[mid]<x"));
    let wrong = image(&t, &early, true);
    compile(&t, "Image", &wrong);
    compile(&t, "Names", NAMES);
    compile(&t, "Bridge", include_str!("../../../entry/Bridge.lean"));
    compile(&t, "Linked", include_str!("Linked.lean"));
    let mismatch = compile(&t, "Disagree", include_str!("Disagree.lean"));
    assert!(mismatch.contains("'Counterexample.different' depends on axioms"));
    reject_at(&t, "Wrong", include_str!("Source.lean"), "iteration");
    t.write("line.lsrk", SPEC);

    // MOVZ W0,#0,LSL #16 has the same effect as MOVZ W0,#0. Exact
    // byte comparison must refuse it even though the layout proof passes.
    link(
        &t,
        &CONTROL.replace(
            "LhitDone:\n    str w2, [x4]\n    mov w0, #0",
            "LhitDone:\n    str w2, [x4]\n    .long 0x52a00000",
        ),
    );
    assert!(image(&t, BODY, false).contains("differs at word 95"));
}

// @ref LLP 0049.019.004#connect-the-portable-loop
#[test]
fn direct_scalar_entry_refines_a_portable_loop() {
    let Some(t) = setup() else { return };
    let body = include_str!("../../../entry/clamp.lsrm");
    t.write("line.lsrk", include_str!("../../../entry/clamp.lsrk"));
    let asm = ".text\n.p2align 5\n.globl _gold_clamp\n_gold_clamp:\n\
        cmp w0,w1\ncsel w0,w0,w1,ls\nstr w0,[x2]\nmov w0,#0\nret\n";
    link(&t, asm);
    // @ref LLP 0049.019.005#flags-and-stopping-rules
    let helper = body
        .replace(
            "\tentry:",
            "\tinline fn order(left:w,right:w):\n\t\tsets nzcv\n\t\tcmp left,right\n\tentry:",
        )
        .replace("cmp value,limit", "order(left: value,right: limit)");
    let input = linked(&t, &helper, true, &[]);
    assert_eq!(input, linked(&t, body, true, &[]));
    // @ref LLP 0049.019.004#carry-a-proof-across-schedules
    compile(&t, "ArmBlock", include_str!("../../../entry/ArmBlock.lean"));
    compile(&t, "Frame", include_str!("../../../entry/Frame.lean"));
    let prepare = |img: &str| {
        for (name, source) in [
            ("Image", img),
            ("Names", NAMES),
            ("Bridge", include_str!("../../../entry/Bridge.lean")),
            ("Nested", include_str!("../../../entry/Nested.lean")),
            ("Effects", include_str!("../../../entry/Effects.lean")),
            ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
            ("Path", include_str!("../../../entry/Path.lean")),
        ] {
            compile(&t, name, source);
        }
    };
    prepare(&input);
    let checked = compile(&t, "Clamp", include_str!("../../../entry/Clamp.lean"));
    assert!(
        checked.contains("'Clamp.agreement' depends on axioms"),
        "{checked}"
    );
    assert!(
        checked.contains("'Clamp.placed' depends on axioms"),
        "{checked}"
    );
    let shifted = include_str!("../../../entry/clamp.lsrk")
        .replace("var n=value", "let original=value\n\tvar n=value")
        .replace("n=n-1", "let before=n\n\t\tn=n-1");
    t.write("line.lsrk", &shifted);
    prepare(&linked(&t, body, true, &[]));
    compile(&t, "Clamp", include_str!("../../../entry/Clamp.lean"));
    for (decl, reg) in [("x0", "nzcv"), ("nzcv", "x0")] {
        let wrong = body.replace("x0,nzcv", decl);
        assert!(linked(&t, &wrong, false, &[]).contains(&format!("undeclared clobber {reg}")));
    }
    // Same register frame and ABI, but the reversed CSEL returns the maximum.
    let reversed = body.replace("value,value,limit,ls", "value,limit,value,ls");
    link(&t, &asm.replace("w0,w0,w1,ls", "w0,w1,w0,ls"));
    prepare(&linked(&t, &reversed, true, &[]));
    compile(
        &t,
        "Max",
        r#"import Path
open ArmBlock ArmBlock.Path Laser.Dispatch
def e : Env := ⟨64,fun _ => none,256⟩
def s : State := ⟨fun i => if i = 0 then 4 else if i = 1 then 9 else 256,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩
example : Reaches words [] e 0 s (fun x t w =>
    x = .ret 4 ∧ t.result = some 9 ∧ w = []) := by
  apply derive
  exact ⟨rfl,rfl,rfl⟩
"#,
    );
    let err = lean(
        &t,
        "Clamp",
        include_str!("../../../entry/Clamp.lean"),
        false,
    );
    assert!(
        err.contains("Clamp.lean:") && err.contains("error:") && !err.contains("timeout"),
        "{err}"
    );
    let swapped = helper.replace("left: value,right: limit", "left: limit,right: value");
    link(&t, &asm.replace("cmp w0,w1", "cmp w1,w0"));
    prepare(&linked(&t, &swapped, true, &[]));
    let err = lean(
        &t,
        "Clamp",
        include_str!("../../../entry/Clamp.lean"),
        false,
    );
    assert!(
        err.contains("Clamp.lean:") && err.contains("error:") && !err.contains("timeout"),
        "{err}"
    );
    // The independent frame check also rejects incomplete data in a
    // standalone proof input, even if no frontend is involved.
    let bad = input.replace("def nzcv : Bool := true", "def nzcv : Bool := false");
    assert_ne!(input, bad);
    compile(&t, "Image", &bad);
    let err = lean(
        &t,
        "Changed",
        include_str!("../../../entry/Bridge.lean"),
        false,
    );
    assert!(err.contains("decide") && err.contains("false"), "{err}");
}

// These queries bind the actual ABI and portable program only. The small
// assembly stub has the right signature but makes no result claim.
fn export(t: &Trial, source: &str, out: usize, ok: bool) -> String {
    link(
        t,
        &format!(
            ".text\n.p2align 5\n.globl _gold_probe\n_gold_probe:\n\
         str w0,[x{out}]\nmov w0,#0\nret\n"
        ),
    );
    t.write("probe.lsrk", source);
    t.write("probe.lsrm",&format!(
        "machine arm64 probe abi align 32:\n\tclobber x0\n\tentry:\n\t\tstr w0,[x{out}]\n\t\tmov w0,#0\n\t\tret\n"
    ));
    t.run(
        LASER,
        &[
            "query",
            "entry",
            "probe.lsrk",
            "probe.lsrm",
            "--symbol-prefix",
            "gold_",
            "--require-linked-entries",
            "control",
            "--proof-input",
            "--with-source",
        ],
        ok,
    )
}

fn module(source: &str) -> laser_ir::IrModule {
    let (k, _) = laser_syntax::compact::lower_selection(source).unwrap();
    let m = laser_ir::elaborate_k("inspect", &k, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

fn pilot(m: &laser_ir::IrModule, name: &str, args: &mut [laser_pilot::Val]) -> String {
    use laser_pilot::{ExecOutcome::*, PilotState, PilotTrap::*, Val};
    match PilotState::new(m, 1000).eval_fn(name, args) {
        Return(Val::Int(n)) => format!(".value {n}"),
        Trap(FuelExhausted) => ".limit".to_owned(),
        Trap(ContractViolation { .. } | Bounds { .. } | Overflow { .. } | DivByZero) => {
            ".stuck".to_owned()
        }
        other => panic!("unexpected Pilot answer {other:?}"),
    }
}

#[test]
fn scalar_order_and_checked_arithmetic_match_pilot() {
    use laser_pilot::Val::Int;
    use std::fmt::Write;
    let Some(t) = setup() else { return };
    // Each case compares an actual Pilot answer with a fresh kernel
    // reduction over the emitted program. Dirty high halves are intentional.
    let source = "@export_abi
pub fn probe(a,b,op:u32) -> u32:
  facets no_gc, fuel
  certify no_alloc
  if op==0: return a+b
  if op==1: return a-b
  if op==2: return a*b
  if op==3: return a/b
  if op==4: return a%b
  if op==5: return a+%b
  if op==6: return a-%b
  if op==7: return a*%b
  if op==8: return a&b
  if op==9: return a|b
  if op==10: return a^b
  if op==11: return a<<b
  if op==12: return a>>b
  if op==13:
    if a==0 or b/a>0: return 11
  if op==14:
    if a!=0 and b/a>0: return 12
  return 17
";
    let mut input = export(&t, source, 3, true);
    let m = module(source);
    input.push_str(
        "\nopen Laser.Portable\ndef scalar (a b op : Nat) := run (fun _ => none) 80
  (initial (fun j => 18446744069414584320 + (if j=0 then a else if j=1 then b else op)) params 0)
  program\nexample : output params = 3 := by decide +kernel\n",
    );
    for op in 0..=14 {
        for (a, b) in [(0, 7), (9, 0), (13, 3), (2147483648, 32), (4294967295, 33)] {
            let result = pilot(&m, "probe", &mut [Int(a), Int(b), Int(op)]);
            writeln!(
                input,
                "example : scalar {a} {b} {op} = {result} := by decide +kernel"
            )
            .unwrap();
        }
    }
    compile(&t, "Arithmetic", &input);
}

#[test]
fn interleaved_scalar_and_slice_slots_follow_the_abi() {
    use laser_pilot::Val::{Int, Slice};
    let Some(t) = setup() else { return };
    let source = "@export_abi
pub fn probe(a:u32,x:Slice[u32],b:u32,y:Slice[u32],c:u32) -> u32:
  facets no_gc, fuel
  certify no_alloc
  return (10000*a)+(1000*x[0])+(100*b)+(10*y[1])+c
";
    let m = module(source);
    let header = laser_emit_c::emit_c_header(&m);
    assert!(header.contains("laser_probe(uint32_t a, LaserSliceU32 x, uint32_t b, LaserSliceU32 y, uint32_t c, uint32_t *out_ret)"),"{header}");
    let result = pilot(
        &m,
        "probe",
        &mut [
            Int(1),
            Slice(vec![Int(2)]),
            Int(3),
            Slice(vec![Int(9), Int(4)]),
            Int(5),
        ],
    );
    assert_eq!(result, ".value 12345");
    let mut input = export(&t, source, 7, true);
    input.push_str(
        "
open Laser.Portable
def interleaved : Nat → Nat
  | 0 => 4294967297 | 1 => 4096 | 2 => 4294967297 | 3 => 4294967299
  | 4 => 8192 | 5 => 4294967298 | 6 => 4294967301 | 7 => 1024 | _ => 0
example : output params = 7 ∧ gpr = [0] ∧ simd = [] ∧ nzcv = false := by decide +kernel
example : run (fun p => if p=4096 then some 2 else if p=8196 then some 4 else none)
    12 (initial interleaved params 0) program = .value 12345 := by decide +kernel\n",
    );
    compile(&t, "Slots", &input);
    let extra = source.replace("c:u32", "c,extra:u32");
    assert!(export(&t, &extra, 7, false).contains("result pointer must fit"));
    let wide = source
        .replace("a:u32", "a:u64")
        .replace("10000*a", "10000*as_u32(a)");
    assert!(export(&t, &wide, 7, true).contains(".long 0"));
    let unsupported = source
        .replace("a:u32", "a:i32")
        .replace("10000*a", "10000*as_u32(a)");
    assert!(export(&t, &unsupported, 7, false).contains("expected u32, u64 or u32 views"));
}

#[test]
fn source_mutations_distinguish_rejection_traps_and_wrong_answers() {
    use laser_pilot::Val::{Int, Slice};
    let Some(t) = setup() else { return };
    link(&t, CONTROL);
    // Four equal ends. The first successful probe leaves lo=3, hi=4,
    // so lo==0 tests the backedge. The exit invariant is never evaluated.
    for (before, after, expected) in [
        ("line[mid]<=x", "line[mid]<=x", ".value 4"),
        ("line[mid]<=x", "line[mid]<x", ".value 0"),
        ("hi<=line.len", "hi<line.len", ".stuck"),
        ("invariant lo<=hi", "invariant lo==0", ".stuck"),
        ("line[mid]", "line[hi]", ".stuck"),
        ("used,x:u32", "x,used:u32", ".value 4294967295"),
        ("lo=mid+1", "lo=mid", ".limit"),
    ] {
        let probe = SPEC.replace(before, after);
        let result = pilot(
            &module(&probe),
            "hit",
            &mut [Slice(vec![Int(7); 4]), Int(4), Int(7)],
        );
        assert_eq!(result, expected, "{after}");
        t.write("line.lsrk", &probe);
        let mut input = image(&t, BODY, true);
        input.push_str(&format!(
            "\nopen Laser.Portable\ndef args : Nat → Nat
  | 0 => 4096 | 1 | 2 => 4 | 3 => 7 | 4 => 1024 | _ => 0
example : run (fun p => if p ≥ 4096 ∧ p < 4112 then some 7 else none) 110
    (initial args params 0) program = {result} := by decide +kernel\n"
        ));
        compile(&t, "Probe", &input);
    }
    t.write("line.lsrk", SPEC);
    let wrong = BODY.replace(", x10, v0", ", v0");
    assert!(image(&t, &wrong, false).contains("undeclared clobber x10"));
    t.write("body.lsrm", include_str!("../fit.lsrm"));
    let query = |flags: &[&str]| {
        let mut args = vec!["query", "entry", "line.lsrk", "body.lsrm"];
        args.extend_from_slice(flags);
        t.run(LASER, &args, false)
    };
    assert!(query(&["--also-source", "hit", "--proof-input"]).contains("requires --with-source"));
    for (flags, why) in [
        (
            vec!["--also-source", "hit", "--also-source", "hit"],
            "distinct companion",
        ),
        (vec!["--also-source", "fit"], "primary cannot"),
        (vec!["--also-source", "absent"], "missing specification"),
        (vec!["--also-source"], "expected --also-source"),
    ] {
        let mut options = vec!["--with-source", "--proof-input"];
        options.extend(flags);
        let log = query(&options);
        assert!(log.contains(why), "{log}");
    }
    let mut many = vec!["--with-source", "--proof-input"];
    for name in ["a", "b", "c", "d", "e", "f", "g", "h", "i"] {
        many.extend(["--also-source", name]);
    }
    assert!(query(&many).contains("up to 8"));
    assert!(query(&["--with-source"]).contains("requires --proof-input"));
    assert!(query(&["--with-source", "--with-source", "--proof-input"]).contains("duplicate"));
}

// Exercise the same edit semantics outside the prefix/search family.
// Change the loop bound after entry, break out of a nested while, then
// break past an unentered loop. Every write targets the same address.
#[test]
fn overwrite_and_break_match_pilot() {
    use laser_pilot::Val::{Int, Slice};
    let Some(t) = setup() else { return };
    let source = "@export_abi
pub fn probe(n:u32, edit cells: Slice[u32]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  var count=n
  for j in 0..<count:
    invariant j<n
    count=0
    while j<n:
      let x=cells[0]
      cells[0]=x+1
      break
    if j==2: break
    for k in 0..<1:
      cells[0]=cells[0]+k
  return cells[0]
";
    let mut args = [Int(4), Slice(vec![Int(7), Int(11)])];
    let answer = pilot(&module(source), "probe", &mut args);
    assert_eq!(answer, ".value 10");
    assert!(matches!(&args[1],Slice(words) if matches!(words.as_slice(),[Int(10),Int(11)])));
    let mut input = export(&t, source, 3, true);
    input.push_str(
        "
open Laser.Portable
def regs : Nat → Nat | 0 => 4 | 1 => 4096 | 2 => 2 | _ => 0
def mem : Memory | 4096 => some 7 | 4100 => some 11 | _ => none
def log := run mem 100 (initial regs params 0) program
-- Malformed store data must fail even outside the typed producer.
example : run mem 1 (initial regs params 0) [.store 1 (.lit 0) (.lit64 4294967296)] =
    .stuck := by decide +kernel
example : log = .wrote 4096 8 (.wrote 4096 8 (.wrote 4096 9
    (.wrote 4096 9 (.wrote 4096 10 (.value 10))))) := by decide +kernel
",
    );
    compile(&t, "Image", &input);
    compile(&t, "Effects", include_str!("../../../entry/Effects.lean"));
    compile(&t, "Names", NAMES);
    compile(&t, "Nested", include_str!("../../../entry/Nested.lean"));
    compile(
        &t,
        "Overwrite",
        r#"import Effects
import Nested
open Laser.Portable
-- The progress marker carries the original 4 after count becomes 0.
-- Match the actual remaining code after the first inner break, including
-- both the branch and second loop after it in the outer body.
def scope := primary.root.inside (.induction "j") 0 4
def body := scope.inside (.guard "j") 0 0
def phase (k) := walk mem k (initial regs params 0) program
def header := headSteps primary (primary.atLoop (.induction "j")) + 2 +
  (scope.body.length - ((scope.focus (.guard "j")).get (by rfl)).length)
def exited := header + 1 + body.body.length
example : phase header = some ([],((phase header).get (by rfl)).2.1,
    scope.atLoop (.guard "j")) := by rfl
example : phase (header+1) = some ([],((phase (header+1)).get (by rfl)).2.1,
    body.body ++ body.after) := by rfl
example : phase exited = some ([(4096,8)],((phase exited).get (by rfl)).2.1,
    body.after.tail) := by rfl
example : ((phase exited).get (by rfl)).2.1 (primary.slot "count") = some (.scalar 0) := by rfl
example : scope.after = progress (primary.atLoop (.induction "j")) 1 4 := by rfl
-- Fallthrough from the untaken branch reaches k, with the same
-- enclosing continuation. Shortening the captured stop changes the result.
def untaken := scope.arm "j" false
example : phase (exited+1) = some ([(4096,8)],((phase (exited+1)).get (by rfl)).2.1,
    untaken.body ++ untaken.after) := by rfl
def afterBreak := ((phase exited).get (by rfl)).2.1
def resumed (stop : Nat) :=
  let owner := primary.root.inside (.induction "j") 0 stop
  let loop := owner.inside (.guard "j") 0 0
  run (update mem 4096 8) 100 afterBreak loop.after.tail
example : resumed 4 = .wrote 4096 8 (.wrote 4096 9
    (.wrote 4096 9 (.wrote 4096 10 (.value 10)))) := by decide +kernel
example : resumed 1 = .wrote 4096 8 (.value 8) := by decide +kernel
example : log.replay mem 4096 = some 10 ∧ log.replay mem 4100 = some 11 := by decide +kernel
example : Returns mem (initial regs params 0) program 10 (log.replay mem) :=
  returns_of_run (by decide +kernel : log.answer = some 10)
"#,
    );
    // Break the inner counted loop on the first outer iteration.
    // On the next, a return bypasses both progress markers.
    let exit = source.replace(
        "for k in 0..<1:\n      cells[0]=cells[0]+k",
        "for k in 0..<2:\n      if j==0: break\n      return cells[0]",
    );
    let mut fresh = [Int(4), Slice(vec![Int(7), Int(11)])];
    assert_eq!(pilot(&module(&exit), "probe", &mut fresh), ".value 9");
    let mut exit_input = export(&t, &exit, 3, true);
    exit_input.push_str(
        "
open Laser.Portable
def beginAt (n : Nat) := initial (fun r => if r = 0 then n else if r = 1 then 4096 else 2) params 0
def mem : Memory | 4096 => some 7 | _ => none
example : run mem 100 (beginAt 0) program = .value 7 := by decide +kernel
example : run mem 100 (beginAt 1) program = .wrote 4096 8 (.value 8) := by decide +kernel
example : run mem 100 (beginAt 4) program = .wrote 4096 8 (.wrote 4096 9 (.value 9)) :=
  by decide +kernel
",
    );
    compile(&t, "Exit", &exit_input);
    let bad = source.replace("j<n\n    count", "j==0\n    count");
    // Pilot withholds writeback on a trap. Only the success path can
    // compare caller-visible slots. The trace below is internal.
    let mut fresh = [Int(4), Slice(vec![Int(7), Int(11)])];
    assert_eq!(pilot(&module(&bad), "probe", &mut fresh), ".stuck");
    assert!(matches!(&fresh[1],Slice(words) if matches!(words.as_slice(),[Int(7),Int(11)])));
    let mut bad_input = export(&t, &bad, 3, true);
    bad_input.push_str(
        "
open Laser.Portable
def regs : Nat → Nat | 0 => 4 | 1 => 4096 | 2 => 2 | _ => 0
def mem : Memory | 4096 => some 7 | 4100 => some 11 | _ => none
example : run mem 100 (initial regs params 0) program =
  .wrote 4096 8 (.wrote 4096 8 .stuck) := by decide +kernel
",
    );
    compile(&t, "BadInvariant", &bad_input);
}

// Check the actual producer, including edits that the return value alone
// cannot distinguish. Altered specifications are never run as machine code.
#[test]
fn producer_edits_match_pilot_and_distinguish_misplaced_stores() {
    use laser_pilot::Val::{Int, Slice};
    use std::fmt::Write;
    let Some(t) = setup() else { return };
    link(&t, CONTROL);
    for (original, replacement, slots, answer, changes) in [
        (
            "line[count]",
            "line[count]",
            [5, 5, 7, 91],
            (3 << 32) | 7,
            vec![(1, 5), (2, 7)],
        ),
        (
            "line[count]",
            "line[count+1]",
            [5, 91, 5, 7],
            (3 << 32) | 7,
            vec![(2, 5), (3, 7)],
        ),
        (
            "if next>as_u64(limit): break",
            "",
            [5, 5, 7, 8],
            (4 << 32) | 8,
            vec![(1, 5), (2, 7), (3, 8)],
        ),
    ] {
        let source = SPEC.replace(original, replacement);
        let m = module(&source);
        t.write("line.lsrk", &source);
        let mut input = image(&t, BODY, true);
        input.push_str(
            "
open Laser.Portable
def regs (used lim : Nat) : Nat → Nat
  | 0 => 8192 | 1 => 3 | 2 => 4096 | 3 => 4 | 4 => used | 5 => lim | _ => 0
def mem (old : Nat) : Memory
  | 4096 => some old | 4100 | 4104 | 4108 => some 91
  | 8192 => some 0 | 8196 => some 2 | 8200 => some 1 | _ => none
def produce (used lim old : Nat) :=
  run (mem old) 64 (initial (regs used lim) other0.params 0) other0.body
",
        );
        let mut cases = vec![(1, 7, 5, slots, answer, changes)];
        if original == replacement {
            let max = u32::MAX as i128;
            cases.extend([
                (1, 4, 5, [5, 91, 91, 91], (1 << 32) | 5, vec![]),
                (
                    1,
                    max,
                    max,
                    [max, max, 91, 91],
                    (2 << 32) | max,
                    vec![(1, max)],
                ),
                (0, 2, 5, [0, 2, 91, 91], (2 << 32) | 2, vec![(0, 0), (1, 2)]),
                (4, 0, 5, [5, 91, 91, 91], (4 << 32) | 91, vec![]),
                (5, 7, 5, [5, 91, 91, 91], u64::MAX as i128, vec![]),
            ]);
        }
        for (used, lim, old, after, packed, writes) in cases {
            let mut args = [
                Slice(vec![Int(0), Int(2), Int(1)]),
                Slice(vec![Int(old), Int(91), Int(91), Int(91)]),
                Int(used),
                Int(lim),
            ];
            let result = pilot(&m, "fit", &mut args);
            assert_eq!(result, format!(".value {packed}"));
            assert!(
                matches!(&args[1],Slice(w) if w.iter().zip(after).all(|(x,y)| matches!(x,Int(n) if *n==y)) && w.len()==4)
            );
            let log = writes.into_iter().rev().fold(result, |tail, (j, x)| {
                format!(".wrote {} {x} ({tail})", 4096 + 4 * j)
            });
            writeln!(
                input,
                "example : produce {used} {lim} {old} = {log} := by decide +kernel"
            )
            .unwrap();
        }
        compile(&t, "Edit", &input);
    }
}

#[test]
fn companion_wide_arithmetic_matches_pilot() {
    use laser_pilot::Val::Int;
    use std::fmt::Write;
    let Some(t) = setup() else { return };
    link(&t, CONTROL);
    let source = format!(
        "{SPEC}
@export_abi
pub fn probe(a,b:u64, op:u32) -> u64:
  facets no_gc, fuel
  certify no_alloc
  if op==0: return a+b
  if op==1: return a-b
  if op==2: return a*b
  if op==3: return a/b
  if op==4: return a%b
  if op==5: return a+%b
  if op==6: return a-%b
  if op==7: return a*%b
  if op==8: return a&b
  if op==9: return a|b
  if op==10: return a^b
  if op==11: return a<<b
  if op==12: return a>>b
  return as_u64(as_u32(a))
"
    );
    t.write("line.lsrk", &source);
    let m = module(&source);
    let mut input = linked(
        &t,
        BODY,
        true,
        &["--also-source", "fit", "--also-source", "probe"],
    );
    input.push_str(
        "
open Laser.Portable
def wide (a b op : Nat) := run (fun _ => none) 32
  (initial (fun j => if j=0 then a else if j=1 then b else op) other1.params 0)
  other1.body
example : other1.wideResult = true ∧ output other1.params = 3 := by decide +kernel
",
    );
    let max = u64::MAX as i128;
    for op in 0..=13 {
        for (a, b) in [
            (0, 7),
            (9, 0),
            (13, 3),
            (max, max),
            (1 << 63, 64),
            (max, 65),
        ] {
            let result = pilot(&m, "probe", &mut [Int(a), Int(b), Int(op)]);
            writeln!(
                input,
                "example : wide {a} {b} {op} = {result} := by decide +kernel"
            )
            .unwrap();
        }
    }
    compile(&t, "Wide", &input);
}

#[test]
fn names_are_optional_data_even_for_long_spelling() {
    let Some(t) = setup() else { return };
    let name = "s".repeat(256);
    let long = format!("{name}z");
    // These share every byte up to the boundary. Truncation would
    // introduce a false ambiguity, or worse, the wrong binding.
    let source = format!(
        "@export_abi
pub fn probe(value:u32) -> u32:
  facets no_gc, fuel
  certify no_alloc
  let {name}=value
  let {long}={name}+1
  return {long}
"
    );
    let data = export(&t, &source, 1, true);
    compile(&t, "Image", &data);
    compile(&t, "Names", NAMES);
    compile(
        &t,
        "Long",
        &format!(
            r#"import Names
open Laser.Portable
set_option maxRecDepth 8192
example : (primary.lookup "{name}").isSome ∧ primary.lookup "{long}" = none ∧
    run (fun _ => none) 3 (initial (fun _ => 6) params 0) program = .value 7 := by decide +kernel
"#
        ),
    );
}

#[test]
fn source_names_require_unique_bindings_and_visible_loops() {
    let Some(t) = setup() else { return };
    let source = "@export_abi
pub fn probe(n,limit:u32) -> u32:
  facets no_gc, fuel
  certify no_alloc
  var x=n
  if x>limit:
    let delta=x-limit
    x=x-delta
  else:
    let delta=limit-x
    x=x+delta
  while x>limit:
    x=x-1
  while x<limit:
    x=x+1
  if x>0:
    while n>limit:
      break
  return x
";
    compile(&t, "Image", &export(&t, source, 2, true));
    compile(&t, "Names", NAMES);
    compile(
        &t,
        "Visibility",
        r#"import Names
open Laser.Portable
example : (primary.lookup "x").isSome ∧ primary.lookup "delta" = none ∧
    primary.lookup "missing" = none ∧ (companion? "probe").isSome = false ∧
    (primary.loop? (.guard "x")).isSome = false ∧
    (primary.loop? (.guard "n")).isSome = false ∧
    (primary.loop? (.induction "x")).isSome = false := by decide +kernel
"#,
    );
    for bad in [
        r#"primary.slot "delta""#,
        r#"primary.slot "missing""#,
        r#"primary.atLoop (.guard "x")"#,
        r#"primary.atLoop (.guard "n")"#,
        r#"companion "absent""#,
    ] {
        let msg = lean(
            &t,
            "Ambiguous",
            &format!("import Names\nopen Laser.Portable\ndef bad := {bad}\n"),
            false,
        );
        assert!(msg.contains("decide") && msg.contains("false"), "{msg}");
    }
}
