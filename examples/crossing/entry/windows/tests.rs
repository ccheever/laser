//! @ref LLP 0049.017.013.011#revision-for-the-trial
use super::{Trial, fs, ready, select};

const VALUES: &[&str] = &["--observe-values"];
const WINDOW: &str = include_str!("window.lsrm");
const TWIST: &str = include_str!("twist.lsrm");

fn delta(label: &str) -> Trial {
    let t = Trial::new(label);
    t.write("deposit.lsrk", include_str!("../frames/delta.lsrk"));
    t
}

fn denied(t: &Trial, code: &str, from: &str, to: &str, reason: &str) {
    let bad = code.replacen(from, to, 1);
    assert_ne!(code, bad);
    let out = select(t, &bad, "bad", VALUES, false);
    assert!(out.contains(reason), "{from} -> {to}\n{out}");
}

#[test]
fn one_body_charges_all_sizes_on_both_ledgers() {
    if !ready() {
        return;
    }
    let t = delta("counted-ledgers");
    select(&t, WINDOW, "window", VALUES, true);
    let info = fs::read_to_string(t.0.join("window/selection.json")).unwrap();
    assert!(
        info.replace(' ', "")
            .contains(r#""width":"cases","lo":4,"hi_exclusive":8"#)
    );
    // 182 + 4 * 210 + 3. Each body separately fits in 256 words.
    let pad = WINDOW.replace(
        "last:\n",
        &format!("last:\n{}", "\t\tmov w9,#0\n".repeat(210)),
    );
    denied(
        &t,
        &pad,
        "start:\n",
        "start:\n\t\tmov w9,#0\n\t\tmov w9,#0\n\t\tmov w9,#0\n",
        "group exceeds path budget",
    );
    let proof = fs::read_to_string(t.0.join("window/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Budget.lean",
        &(proof
            + r#"
namespace Laser.Entry
def structureCharge (base : Nat) : Option Nat := do
  let cost ← Batch.Budget.walk (CodeIndex.read authored) (groupPoints.map fun p => p.cut.pc)
    (Batch.Budget.weights groupPoints) 1 1030 {spent := base}
  return cost.spent
def pathCharge (base : Nat) : Option Nat := do
  let env := start false 0 params
  let live := env.filter (fun p => match p.2 with | .addr .. | .out => true | _ => false)
  let g : Batch.Graph := ⟨CodeIndex.read authored,0,authored.length,groupPoints,clobbers,[],live⟩
  let (_,work) ← g.explore env g.chunks ⟨base,0,[]⟩
  return work.spent
example : structureCharge 0 = some 182 ∧ structureCharge 842 = some 1024 ∧
    structureCharge 843 = none := by decide +kernel
example : pathCharge 0 = some 182 ∧ pathCharge 842 = some 1024 ∧
    pathCharge 843 = none := by decide +kernel
end Laser.Entry
"#),
    );
    t.run("lean", &["-DwarningAsError=true", "Budget.lean"], true);
}

#[test]
fn counted_access_uses_the_reaching_definition() {
    if !ready() {
        return;
    }
    let t = delta("counted-access");
    let reload = WINDOW
        .replace("str q1,[x0]\n", "")
        .replace("cmp w1,#5", "str q1,[x0]\n\t\tldr q1,[x0]\n\t\tcmp w1,#5")
        .replace("cmp w1,#6", "cmp w1,#6\n\t\tmov w1,#0");
    select(&t, &reload, "updated", VALUES, true);
    denied(
        &t,
        &reload,
        "ldr q2,[x7]",
        "str q1,[x0]\n\t\tldr q2,[x7]",
        "final view cells",
    );
    for (from, to, why) in [
        ("sub w6,w1,#4", "sub w6,w1,#5", "known in-window"),
        ("x7,x0,w6", "x7,x0,w4", "known in-window"),
        ("x7,x0,w6", "x7,x0,w1", "outside group"),
        (
            "x7,x0,w6",
            "x7,x0,w6,uxtw #2\n\t\tadd x7,x7,w6",
            "outside group",
        ),
        ("x7,x8,x9", "x7,x9", "group refused"),
        ("cmp w1,#6", "mov w1,#0\n\t\tcmp w1,#6", "result after"),
        ("cmp w1,#6", "cmp w1,#6\n\t\tcmp w1,#5", "result after"),
        ("v7.s[2],w11", "v7.s[2],w10", "result after"),
        ("4..<8", "4..<7", "transition"),
        ("4..<8", "4..<9", "result after"),
        ("4..<8", "0..<8", "cases needs"),
        ("4..<8", "4..<18", "cases needs"),
        (" in 4..<8", "", "cases needs"),
    ] {
        denied(&t, WINDOW, from, to, why);
    }
    let fixed = WINDOW.replace("sub w6,w1,#4", "mov w6,#0");
    denied(
        &t,
        &fixed,
        "group last cases",
        "group last 4",
        "remaining count",
    );
}

#[test]
fn counted_handoff_requires_exact_progress_and_result() {
    if !ready() {
        return;
    }
    let t = Trial::new("counted-handoff");
    t.write("deposit.lsrk", include_str!("twist.lsrk"));
    select(&t, TWIST, "twist", VALUES, true);
    denied(
        &t,
        &WINDOW.replace("count=w4", "sum=w4"),
        "delta abi",
        "twist abi",
        "group at pc",
    );
    for (from, to) in [
        ("add x0,x0,w1", "add x0,x0,w6"),
        ("add x2,x2,w1", "add x2,x2,w6"),
        ("mov w1,#0", "mov w1,#1"),
        ("wzr,w14,eq", "wzr,w14,ne"),
        ("w13,wzr,eq", "w13,wzr,ne"),
    ] {
        denied(
            &t,
            TWIST,
            from,
            to,
            if from.starts_with("w") {
                "transition"
            } else {
                "group refused"
            },
        );
    }
    t.write(
        "deposit.lsrk",
        &include_str!("twist.lsrk")
            .replace("edit second", "second")
            .replace("second[i]=a-%b", ""),
    );
    let err = select(&t, TWIST, "bad", VALUES, false);
    assert!(err.contains("authority"), "{err}");
}

fn diamond() -> String {
    let source = WINDOW
        .replace("group last cases remaining w1", "group pending cases remaining w1 in 4..<8 carry count=w4\n\tgroup last cases remaining w10")
        .replace("entry:\n","proc echo(w1)->w10 clobber x10\n\tentry:\n\t\tstp x29,x30,[sp,#-16]!\n\t\tmov x29,sp\n")
        .replace("mov w0,#0","mov w0,#0\n\t\tldp x29,x30,[sp],#16")
        .replace("b.lo last","b.lo pending")
        .replace("b.hs run\n\tlast:", "b.hs run\n\tpending:\n\t\tcmp w1,#4\n\t\tb.ne other\n\t\tbl echo\n\t\tb meet\n\tother:\n\t\tbl echo\n\tmeet:\n\t\tmov w1,#0\n\t\tb last\n\tlast:\n\t\tmov w1,w10");
    source + "\techo:\n\t\tmov w10,w1\n\t\tret\n"
}

#[test]
fn counted_calls_share_work_and_relocate_the_count() {
    if !ready() {
        return;
    }
    let t = Trial::new("counted-calls");
    let src = concat!(
        "fn echo(a:u32)->u32:\n\tfacets no_gc, fuel\n\tcertify no_alloc\n\treturn a\n\n",
        include_str!("../frames/delta.lsrk")
    );
    t.write("deposit.lsrk", src);
    let code = diamond();
    select(&t, &code, "calls", VALUES, true);
    let proof = fs::read_to_string(t.0.join("calls/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    // Replay both sides, even though each count only takes one.
    // 182 + two frame words + seven pops + 4 * (13 + one reload).
    t.write(
        "Calls.lean",
        &(proof
            + r#"
namespace Laser.Entry
def structureCharge (base : Nat) : Option Nat := do
  let cost ← Batch.Budget.walk (CodeIndex.read authored) (groupPoints.map fun p => p.cut.pc)
    (Batch.Budget.weights groupPoints) 3 1030 {spent := base}
  return cost.spent
def pathCharge (base : Nat) : Option Nat := do
  let env := start false 0 params
  let live := env.filter (fun p => match p.2 with | .addr .. | .out => true | _ => false)
  let subs ← leaves
  let g : Batch.Graph := ⟨CodeIndex.read authored,2,76,groupPoints,clobbers,subs,live⟩
  let (_,work) ← g.explore env g.chunks ⟨base+2,3,[]⟩
  return work.spent
example : structureCharge 0 = some 247 ∧ structureCharge 777 = some 1024 ∧
    structureCharge 778 = none := by decide +kernel
example : pathCharge 0 = some 247 ∧ pathCharge 777 = some 1024 ∧
    pathCharge 778 = none := by decide +kernel
def permissions : Bool := Id.run do
  let r := Batch.File.mk [(0,.addr 0 false),(1,.data (.lit 0)),(2,.data (.arg 1))] [] false
  let address := fun i => Batch.Item.plain (.arm (.quad (.address 6 0 i)))
  let some copy := r.issue 0 none [6] (address 1) | return false
  let some tip := r.issue 3 (some 3) [6] (address 2) | return false
  return !copy.active && tip.active && Batch.ptr copy.regs 6 == some (0,0,false) &&
    Batch.ptr tip.regs 6 == some (0,3,false) &&
    (copy.transfer 1 [] ⟨false,false,1,none,6,.offset,0⟩).isNone &&
    (tip.transfer 3 [1] ⟨true,false,1,none,6,.offset,0⟩).isNone &&
    (r.issue 3 none [6] (address 2)).isNone &&
    (r.issue 3 (some 3) [] (address 2)).isNone
example : permissions = true := by decide +kernel
end Laser.Entry
"#),
    );
    t.run("lean", &["-DwarningAsError=true", "Calls.lean"], true);
    denied(&t, &code, "mov w1,#0", "mov w10,#0", "group refused");
    denied(&t, &code, "b meet", "b pending", "transition");
    denied(
        &t,
        &code,
        "b meet",
        "b.eq meet\n\t\tb meet",
        "live zero comparison",
    );
}
