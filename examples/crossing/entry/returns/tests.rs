//! @ref LLP 0049.017.013.009#revision-for-implementation
use super::{Trial, fs, ready, select};

const VALUES: &[&str] = &["--observe-values"];
const DUO: &str = include_str!("duo.lsrm");
const DELTA: &str = include_str!("delta.lsrm");

fn refuse(t: &Trial, text: &str, from: &str, to: &str, reason: &str) {
    let replaced = text.replacen(from, to, 1);
    assert_ne!(text, replaced);
    let err = select(t, &replaced, "bad", VALUES, false);
    assert!(err.contains(reason), "{from}\n{err}");
}

#[test]
fn applied_window_is_part_of_the_answer() {
    if !ready() {
        return;
    }
    let t = Trial::new("last-window");
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    select(&t, DUO, "duo", VALUES, true);
    // Make the sum read its difference back after a store.
    let reload = DUO.replace("sub w4,w4,w12", "ldr w12,[x2,#4]\n\t\tsub w4,w4,w12");
    select(&t, &reload, "reload", VALUES, true);
    refuse(
        &t,
        &reload,
        "ldr w12,[x2,#4]",
        "ldr w12,[x2]",
        "result after",
    );
    refuse(&t, DUO, "cmp w1,#3", "cmp w1,#4", "remaining count");
    refuse(
        &t,
        DUO,
        "str w13,[x0,#4]",
        "str w12,[x0,#4]",
        "final view cells",
    );
    refuse(&t, DUO, "sub w4,w4,w12", "sub w4,w4,w13", "result after");
    refuse(&t, DUO, "cbz w1,done", "mov w10,w1", "span guard");
    refuse(&t, DUO, "ldp x29,x30,[sp],#16", "", "group refused");
    refuse(
        &t,
        DUO,
        "b.lo done",
        "b.lo miss\n\t\tb hit\n\tmiss:\n\t\tstr w4,[x0]\n\t\tb done\n\thit:",
        "short-view exit",
    );
}

#[test]
fn comparisons_observe_the_defining_instruction() {
    if !ready() {
        return;
    }
    let t = Trial::new("saved-comparison");
    t.write("deposit.lsrk", include_str!("../frames/delta.lsrk"));
    select(&t, DELTA, "first", VALUES, true);
    select(&t, include_str!("direct.lsrm"), "direct", VALUES, true);
    let across = DELTA.replace(
        "str w8,[x2]",
        "str w8,[x2]\n\t\tldr w8,[x0]\n\t\tb take\n\ttake:",
    );
    select(&t, &across, "copy", VALUES, true);
    refuse(
        &t,
        &across,
        "ldr w8,[x0]",
        "ldr w8,[x0]\n\t\tcmp w8,#0",
        "cannot establish",
    );
    refuse(&t, DELTA, "cmp w8,#0", "cmp w8,#1", "cannot establish");
    refuse(&t, DELTA, "cmp w8,#0", "", "live zero comparison");
    // A declaration does not pass flags even if every incoming edge did compare.
    refuse(&t, DELTA, "cmp w1,#8", "", "live unsigned comparison");
    // The threshold uses the original count. Subtracting after the
    // comparison cannot refine its taken arm to 16 remaining.
    refuse(
        &t,
        DELTA,
        "sub w1,w1,#16\n\t\tadd v18.4s,v18.4s,v19.4s\n\t\tadd v4.4s,v4.4s,v2.4s\n\t\tcmp w1,#16",
        "cmp w1,#16\n\t\tsub w1,w1,#16\n\t\tadd v18.4s,v18.4s,v19.4s\n\t\tadd v4.4s,v4.4s,v2.4s",
        "transition",
    );
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    let before_call = DUO
        .replace("cmp w1,#3\n\t\t", "")
        .replace("bl difference", "cmp w1,#3\n\t\tbl difference");
    let err = select(&t, &before_call, "blocked", VALUES, false);
    assert!(err.contains("live unsigned comparison"), "{err}");
}

#[test]
fn arithmetic_with_a_different_flag_effect_cannot_transport() {
    if !ready() {
        return;
    }
    let t = Trial::new("comparison-model");
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    select(&t, DUO, "duo", VALUES, true);
    let proof = fs::read_to_string(t.0.join("duo/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Effects.lean",
        &(proof
            + r#"
namespace Laser.Entry
-- ADD, SUB, AND (W), ADD and SUB immediate, ADD cursor (X).
-- A supported S form writes flags. ADDS X remains unsupported. Compare-immediate is
-- a separate writer even when the destination is the zero register.
def pairs : List (Nat × Nat) :=
  [(0x0b0700c9,0x2b0700c9),(0x4b0700c8,0x6b0700c8),(0x0a0700c8,0x6a0700c8),
   (0x11000421,0x31000421),(0x51000421,0x71000421)]
example : pairs.all (fun p =>
    ((Batch.decodeItem 9 p.1).any Batch.Item.keeps) &&
    ((Batch.decodeItem 9 p.2).map Batch.Item.keeps == some false)) = true := by decide +kernel
example : (Batch.decodeItem 9 0xb1002000).isNone = true := by decide +kernel
example : (Batch.decodeItem 9 0x91002000).any Batch.Item.keeps = true := by decide +kernel
-- ORR is a separate non-writing instruction, unlike ANDS.
example : ((Batch.decodeItem 9 0x2a0700c8).map Batch.Item.keeps) = some true := by decide +kernel
example : ((Batch.decodeItem 9 0x71000c3f).map Batch.Item.keeps) = some false := by decide +kernel
example : ((Batch.decodeItem 9 0x6ea18400).map Batch.Item.keeps) = some true := by decide +kernel
example : ((Batch.decodeItem 9 0x94000002).map Batch.Item.keeps) = some false := by decide +kernel
-- One portable row preserves both cells and increments its carry.
-- After two rows both the result's index and carry have changed.
def twoRows (ix carry : Nat) : Bool :=
  let boundary : Batch.Boundary := ⟨[.arg 2],[]⟩
  let answer := E.calc .plus (.arg 0) (.arg 2)
  let output := E.calc .plus (.calc .plus (.arg 0) (.lit ix))
                            (.calc .plus (.arg 2) (.lit carry))
  let row := [E.sample 0, E.sample 2, E.calc .plus (.arg 2) (.lit 1)]
  Batch.covers [] row Batch.fresh (Batch.Network.resultAt boundary output answer)
    2 0 (Batch.logical boundary)
example : twoRows 2 2 = true := by decide +kernel
example : twoRows 0 2 = false := by decide +kernel
example : twoRows 2 0 = false := by decide +kernel
end Laser.Entry
"#),
    );
    t.run("lean", &["-DwarningAsError=true", "Effects.lean"], true);
}
