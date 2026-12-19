//! @ref LLP 0049.017.013.004#the-visit-contract
use super::{Trial, ready, select};

const K: &str = include_str!("lift.lsrk");
const M: &str = include_str!("lift.lsrm");

#[test]
fn selected_local_calls_require_a_live_frame() {
    if !ready() {
        return;
    }
    let t = Trial::new("visit-frame");
    t.write("deposit.lsrk", K);
    assert!(select(&t, M, "lift", &[], true).contains("local-call-u32-trace"));
    let proof = std::fs::read_to_string(t.0.join("lift/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Edges.lean",
        &(proof
            + r#"
namespace Laser.Entry.Local
example : Ready 0xffffffff 0xffffffff 4294967294 1 := by unfold Ready; decide +kernel
example : Ready 0x80000000 0xffffffff 2147483647 1 := by unfold Ready; decide +kernel
example : ¬ Ready 0x80000000 0x7fffffff 0 2147483648 := by unfold Ready; decide +kernel
example : ¬ Ready 0xffffffff 0xffffffff 4294967295 1 := by unfold Ready; decide +kernel
example : decodeOp 9 0x97fffffa = some (.call 3) := by decide +kernel
example : (decodeOp 4 0x97fffffa).isNone := by decide +kernel
-- The visit is 27 words plus four repeated exit words and three
-- two-word calls, with four helper words excluded. Check actual cost.
def budget (spent : Nat) : Option Nat := do
  let leaves ← contracts authored clobbers procs
  let boot := start false 0 params
  let live := boot.filter (fun p => match p.2 with | .addr .. | .out => true | _ => false)
  let g := Context.mk (CodeIndex.read authored) 23 cut clobbers live leaves
  let (_,w) ← walk g 256 2 boot 0 ⟨spent+2,3,[]⟩
  let (_,work) ← walk g 256 cut.pc (formal [6,1,4] ++ live) 0 w
  return work.spent
example : budget 0 = some 33 ∧ budget 991 = some 1024 ∧ budget 992 = none := by
  decide +kernel
end Laser.Entry.Local
"#),
    );
    t.run("lean", &["Edges.lean"], true);
    for (from, to) in [
        ("stp x29,x30,[sp,#-16]!", ""),
        ("mov x29,sp", "mov x29,x30"),
        ("ldp x29,x30,[sp],#16", ""),
        ("ldp x29,x30,[sp],#16", "ldp x29,x30,[sp],#32"),
        ("sub w11,w8,w9", "mov w11,w30"),
        ("sub w11,w8,w9", "sub w11,w8,w9\n\t\tmov w4,#0"),
        ("sub w11,w8,w9", "sub w11,w8,w9\n\t\tbl combine"),
        ("sub w11,w8,w9", "sub w11,w8,w9\n\t\tstr w11,[x0]"),
        ("b.lo done", "b.lo combine"),
        ("cmp w3,w1", "cmp w3,w1\n\t\tbl combine"),
        ("clobber x11\n", "clobber x11,x4\n"),
        ("w8,w9)->w11", "w9,w8)->w11"),
        ("w8,w9)->w11", "w8,w8)->w11"),
        ("bl difference", "bl combine"),
        ("bl difference", "b difference"),
        ("bl difference", "bl visit"),
        ("bl difference", "bl difference\n\t\tb.lo done"),
        ("mov w4,w11", "mov w4,w8"),
        ("mov w0,#0", "mov w0,#0\n\t\tb restore\n\trestore:"),
        ("mov w0,#0", "mov w0,#0\n\t\tmov w6,w6"),
    ] {
        let next = M.replacen(from, to, 1);
        assert_ne!(next, M);
        select(&t, &next, "refuse", &[], false);
    }
}

#[test]
fn ordered_memory_survives_calls() {
    if !ready() {
        return;
    }
    let t = Trial::new("visit-roots");
    t.write("deposit.lsrk", K);
    for (from, to) in [
        ("cmp w3,w1", "cmp w1,w3"),
        ("b.lo done", "b.hs done"),
        ("ldr w8,[x0", "ldr w8,[x2"),
        ("str w10,[x0", "str w10,[x2"),
        ("sub w1,w1,#1", "sub w1,w1,#2"),
        ("add w6,w6,#1", "mov w6,w6"),
        ("w8,w4\n\t\tldr w9,[x2,w6,uxtw #2]", "w8,w4"),
        ("w8,w4\n\t\tldr w9,[x2,w6,uxtw #2]", "w8,w4\n\t\tmov w9,w11"),
        ("str w4,[x5]", "str w4,[x0]"),
        ("ldr w8,[x0,w6", "ldr w8,[x0,w1"),
        ("str w11,[x2", "str w11,[x0"),
    ] {
        let next = M.replacen(from, to, 1);
        assert_ne!(next, M);
        select(&t, &next, "refuse", &[], false);
    }
}

#[test]
fn identical_leaf_bodies_do_not_erase_call_identity() {
    if !ready() {
        return;
    }
    let t = Trial::new("visit-decoy");
    let src = K
        .replace(
            "@export_abi",
            &format!(
                "{}@export_abi",
                K.split("@export_abi")
                    .next()
                    .unwrap()
                    .split_once("fn difference")
                    .unwrap()
                    .1
                    .replacen("(a,b:u32)", "fn duplicate(a,b:u32)", 1)
            ),
        )
        .replace("total=difference", "total=duplicate");
    t.write("deposit.lsrk", &src);
    let m = M
        .replace("entry:", "proc duplicate(w8,w9)->w11 clobber x11\n\tentry:")
        .replace("bl difference\n\t\tmov w4", "bl duplicate\n\t\tmov w4")
        + "\tduplicate:\n\t\tsub w11,w8,w9\n\t\tret\n";
    select(&t, &m, "same", &[], true);
    let swapped = m
        .replace("bl duplicate", "bl placeholder")
        .replace("bl difference", "bl duplicate")
        .replace("bl placeholder", "bl difference");
    let log = select(&t, &swapped, "swapped", &[], false);
    assert!(log.contains("local call disagrees"), "{log}");
}

#[test]
fn sparse_calls_observe_both_paths_and_view_authority() {
    if !ready() {
        return;
    }
    let t = Trial::new("visit-sparse");
    t.write("deposit.lsrk", include_str!("repair.lsrk"));
    let m = include_str!("repair.lsrm");
    let report = select(&t, m, "correct", &[], true);
    assert!(report.contains(r#""private_frame_bytes":16"#), "{report}");
    for (from, to) in [
        ("str w8,[x2", "str w8,[x0"),
        ("cbz w8,skip", "cbnz w8,skip"),
        ("mask=w5", "mask=w4"),
        ("eor w8,w8,w5", "eor w8,w8,w9"),
        ("clobber x8\n", "clobber x8,x5\n"),
        ("clobber x8\n", "clobber x8,x19\n"),
        ("cbz w8,skip", "cbz w8,done"),
        ("str w4,[x6]", "str w4,[x6]\n\t\tb restore\n\trestore:"),
    ] {
        let bad = m.replacen(from, to, 1);
        assert_ne!(bad, m);
        select(&t, &bad, "bad", &[], false);
    }
}
