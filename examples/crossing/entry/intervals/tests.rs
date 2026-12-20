//! @ref LLP 0049.017.013.012#work-and-evidence
use super::{Trial, fs, ready, select};

const EXACT: &str = include_str!("exact.lsrm");
const FLAGS: &[&str] = &["--observe-values"];

fn trial(label: &str) -> Trial {
    let t = Trial::new(label);
    t.write("deposit.lsrk", include_str!("../windows/twist.lsrk"));
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t
}

fn deny(t: &Trial, from: &str, to: &str, reason: &str) {
    let bad = EXACT.replacen(from, to, 1);
    assert_ne!(bad, EXACT);
    let log = select(t, &bad, "bad", FLAGS, false);
    assert!(log.contains(reason), "{from} -> {to}\n{log}");
}

#[test]
fn all_ten_groups_share_the_budget() {
    if !ready() {
        return;
    }
    let t = trial("ten-groups");
    let ok = select(&t, EXACT, "exact", FLAGS, true);
    assert!(ok.contains(r#""visit_limit":1139"#));
    let proof = fs::read_to_string(t.0.join("exact/selection.lean")).unwrap();
    let (context, _) = proof
        .split_once("theorem checked : Batch.decodeItems")
        .unwrap();
    t.write(
        "Checks.lean",
        &format!("{context}{}", include_str!("Checks.lean")),
    );
    t.run("lean", &["-DwarningAsError=true", "Checks.lean"], true);
    deny(
        &t,
        "visits 1139",
        "visits 1138",
        "group exceeds path budget",
    );
    for (from, to, reason) in [
        ("span 24", "span 22", "cases needs"),
        ("span 24", "span 33", "budget in"),
        ("visits 1139", "visits 2049", "budget in"),
        ("budget span 24 visits 1139\n\t", "", "cases needs"),
        (
            "budget span",
            "budget span 24 visits 1139\n\tbudget span",
            "one budget",
        ),
        ("8..<24", "7..<24", "cases needs"),
    ] {
        deny(&t, from, to, reason);
    }
}

#[test]
fn replayed_paths_are_kernel_equalities() {
    if !ready() {
        return;
    }
    let t = trial("checked-paths");
    // A dead flag write must still communicate the zeroed upper half.
    let code = EXACT.replacen("sub w6,w1,#8", "subs w6,w1,#8", 1);
    select(&t, &code, "alternate", FLAGS, true);
    let proof = fs::read_to_string(t.0.join("alternate/selection.lean")).unwrap();
    // Decrease the proposed work only. The downstream total still fits.
    let changed = proof.replace(
        "let rhs := toExpr (some x)",
        "let rhs := toExpr (some (x.1,x.2.map fun (r,w) => (r,{w with spent := w.spent-1})))",
    );
    assert_ne!(changed, proof);
    t.write("FalseCost.lean", &changed);
    let log = t.run("lean", &["-DwarningAsError=true", "FalseCost.lean"], false);
    assert!(log.contains("(kernel) declaration type mismatch"), "{log}");
}

#[test]
fn first_period_and_unsigned_edges() {
    if !ready() {
        return;
    }
    let t = trial("edge-facts");
    deny(&t, "tbnz w1,#4", "tbnz w1,#3", "bit branch at pc");
    deny(&t, "b.hi LTwiDone", "b.hs LTwiDone", "group refused");
    deny(&t, "w12,wzr,hi", "w12,wzr,hs", "group at pc");
}

#[test]
fn extents_and_masks_use_the_reaching_value() {
    if !ready() {
        return;
    }
    let t = trial("mixed-width");
    deny(
        &t,
        "sbfx x7,x1,#4,#1",
        "ubfx x7,x1,#4,#1",
        "shifted cursor outside group",
    );
    deny(&t, "lsr x13,x13,x12", "lsr x13,x1,x12", "group refused");
    deny(
        &t,
        "sshll2 v25.4s,v6.8h",
        "sshll v25.4s,v6.4h",
        "group at pc",
    );
}

#[test]
fn shifted_registers_transfer_to_delta() {
    if !ready() {
        return;
    }
    let t = Trial::new("shifted-delta");
    t.write("deposit.lsrk", include_str!("../frames/delta.lsrk"));
    let code = include_str!("../windows/window.lsrm")
        .replace("cmp w3,w1\n\t\tb.lo done", "cmp w1,w3\n\t\tb.hi done")
        .replace(
            "start:\n",
            "start:\n\t\tmov w6,#-1\n\t\tadd w6,w6,#1\n\t\tlsr w7,w6,#1\n",
        )
        .replace("sub w6,w1,#4", "ubfx x6,x1,#0,#2")
        .replace("add x7,x0,w6,uxtw #2", "add x7,x0,x6,lsl #2")
        .replace("add x8,x2,w6,uxtw #2", "add x8,x2,x6,lsl #2")
        .replace("umov w7,v4.s[0]", "fmov w7,s4");
    select(&t, &code, "shifted", FLAGS, true);
}
