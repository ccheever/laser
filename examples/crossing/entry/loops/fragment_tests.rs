//! @ref LLP 0049.017.013.003#revision-before-the-trial
use super::{Trial, ready, select};

#[test]
fn longer_procedures_pay_for_every_path() {
    if !ready() {
        return;
    }
    let t = Trial::new("long-sweep");
    t.write("deposit.lsrk", include_str!("sweep.lsrk"));
    let code = include_str!("sweep.lsrm");
    let report = select(&t, code, "sweep", &[], true);
    for value in [
        r#""peak_words":50"#,
        r#""path_steps":286"#,
        r#""fragments":7"#,
    ] {
        assert!(report.contains(value), "{report}");
    }
    let more = include_str!("deep.lsrm");
    assert!(select(&t, more, "deep", &[], true).contains(r#""path_steps":310"#));
    // The first wide group and tail really share their last step.
    // Four fewer words, but the six-word suffix is visited twice.
    let shared = code
        .replacen("0..<9", "0..<8", 1)
        .replacen("sub w1,w1,#9\n\t\tb pass1", "sub w1,w1,#8\n\t\tb last", 1)
        .replacen("cbz w1,pass2", "cbz w1,pass2\n\tlast:", 1);
    let joined = select(&t, &shared, "joined", &[], true);
    assert!(joined.contains(r#""path_steps":288"#), "{joined}");
    let changed = code.replacen("acc,acc,item", "acc,acc,pos", 1);
    assert!(select(&t, &changed, "wrong", &[], false).contains("range 1 at pc"));
    let mut proof = std::fs::read_to_string(t.0.join("sweep/selection.lean")).unwrap();
    assert!(proof.contains("#print axioms fragmentBudget"));
    let missing = proof.replace("theorem fragmentBudget", "theorem omitted");
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write("Missing.lean", &missing);
    assert!(
        t.run("lean", &["Missing.lean"], false)
            .contains("fragmentBudget")
    );
    let forged = proof.replace("headers 50 286 allowSplit", "headers 49 286 allowSplit");
    assert_ne!(forged, proof);
    t.write("Forged.lean", &forged);
    assert!(t.run("lean", &["Forged.lean"], false).contains("is false"));
    proof.push_str(
        r#"
namespace Laser.Entry
example : Fragments.fits authored headers 50 286 true = true := by decide +kernel
example : Fragments.fits authored headers 49 286 true = false := by decide +kernel
example : Fragments.fits authored headers 50 285 true = false := by decide +kernel
example : Fragments.fits authored headers 50 286 false = false := by decide +kernel
example : Fragments.fits authored (headers.drop 1) 50 286 true = false := by decide +kernel
-- A tiny acyclic graph. Ten conditional branches with the same two
-- successors exhaust aggregate work, even though each path is short.
def fan (k : Nat) : List Code :=
  ((List.range k).map fun i => Code.basic (.test 1 true (i+1))) ++ [.basic .ret]
example : Fragments.fits (fan 9) [] 10 1023 true = true ∧
    Fragments.fits (fan 10) [] 11 2047 true = false := by decide +kernel
example : Fragments.fits [.basic (.jump 0)] [] 1 1 true = false := by decide +kernel
-- Both checked roots reach the same suffix. Count its words at
-- each root. One more instruction is still within the step budget.
def shared (k : Nat) : List Code :=
  [.basic (.test 1 true 2), .basic (.jump 3), .basic (.jump 3)] ++
    List.replicate k (.basic (.imm true 4 0)) ++ [.basic .ret]
example : Fragments.fits (shared 254) [1,2] 256 513 true = true := by decide +kernel
example : Fragments.fits (shared 255) [1,2] 257 515 true = false := by decide +kernel
-- A straight path, ten independent choices. The physical walk is
-- small. Expanding all selects would exceed the separate split cap.
def choices : List Code :=
  (List.replicate 10 [Code.basic (.decision (.compare 1 true 0)),
    Code.basic (.decision (.select 2 3 4 true))]).flatten ++ [.basic .ret]
example : Fragments.fits choices [] 21 21 false = true ∧
    Fragments.fits choices [] 21 21 true = false := by decide +kernel
example (s : Bool) (check : Bool → Option Bool) :
    selectReplay false s check = (true,check true) := rfl
end Laser.Entry
"#,
    );
    t.write("Budget.lean", &proof);
    t.run("lean", &["-DwarningAsError=true", "Budget.lean"], true);
}

#[test]
fn pointers_capture_indices_and_die_on_overwrite() {
    if !ready() {
        return;
    }
    let t = Trial::new("live-pointer");
    t.write("deposit.lsrk", include_str!("brighten.lsrk"));
    let code = include_str!("retain.lsrm");
    let flags = &["--commute-edits", "cells:1"];
    for (i, bad) in [
        code.replace("stores root", "root"),
        code.replace("stores root: x0", "stores root: x3"),
        code.replace("stores root", "root")
            .replace("addr:", "stores addr:"),
    ]
    .into_iter()
    .enumerate()
    {
        let log = select(&t, &bad, &format!("unauthorized{i}"), flags, false);
        assert!(log.contains("undeclared store base"), "{log}");
    }
    for width in ["w", "x"] {
        let stale = code
            .replace(
                "\tentry:",
                &format!("\tinline fn clear(out a:{width},b:{width}):\n\t\tmov a,b\n\tentry:"),
            )
            .replace(
                "\t\tput(",
                &format!("\t\tclear(out a: {width}6,b: {width}4)\n\t\tput("),
            );
        let log = select(&t, &stale, &format!("overwrite{width}"), flags, false);
        assert!(log.contains("operand"), "{log}");
    }
    for (i, bad) in [
        code.replace("ldr q1,[x6]", "mov w5,w6\n\t\tldr q1,[x6]"),
        code.replace("\t\tadd x6,x0,w4,uxtw #2\n", "")
            .replace("\twide:", "\t\tadd x6,x0,w4,uxtw #2\n\twide:"),
    ]
    .into_iter()
    .enumerate()
    {
        let log = select(&t, &bad, &format!("invalid{i}"), flags, false);
        assert!(log.contains("operand"), "{log}");
    }
    let advanced = code
        .replace("\t\tadd w4,w4,#4\n", "")
        .replace("\t\tput(", "\t\tadd w4,w4,#4\n\t\tput(");
    select(&t, &advanced, "advanced", flags, true);
    for (i, change) in [
        "mov w6,w4",
        "mov x6,x4",
        "cbz w2,skip\n\t\tmov w6,w4\n\tskip:",
    ]
    .into_iter()
    .enumerate()
    {
        let bad = advanced.replace(
            "put(stores root: x0",
            &format!("{change}\n\t\tput(stores root: x0"),
        );
        let log = select(&t, &bad, &format!("stale{i}"), flags, false);
        assert!(log.contains("operand"), "{log}");
    }
    let wide = code.replace("str data,[addr]", "stp data,data,[addr]");
    let log = select(&t, &wide, "wide", flags, false);
    assert!(log.contains("range 1 at pc"), "{log}");
    t.write("deposit.lsrk", include_str!("calibrate.lsrk"));
    select(
        &t,
        include_str!("packed_live.lsrm"),
        "pair",
        &["--commute-edits", "cells:2"],
        true,
    );
}
