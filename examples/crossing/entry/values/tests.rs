//! @ref LLP 0049.017.013.005#revision-for-selection
use super::{Trial, ready, select};

const LIFT: &str = include_str!("../visit/lift.lsrk");
const INLINE: &str = include_str!("lift.lsrm");
const MIXED: &str = include_str!("mixed.lsrm");
const REPAIR: &str = include_str!("../visit/repair.lsrk");
const CHOOSE: &str = include_str!("select.lsrm");
const PERMIT: &[&str] = &["--observe-values"];

fn deny(t: &Trial, text: &str, cases: &[(&str, &str)]) {
    for (a, b) in cases {
        let change = text.replacen(a, b, 1);
        assert_ne!(text, change);
        select(t, &change, "deny", PERMIT, false);
    }
}

#[test]
fn observation_is_explicit_and_scoped() {
    if !ready() {
        return;
    }
    let t = Trial::new("value-boundary");
    t.write("deposit.lsrk", LIFT);
    for flags in [
        &[][..],
        &["--observe-values", "--observe-values"],
        &["--commute-edits", "left:1", "--observe-values"],
    ] {
        select(&t, INLINE, "bad", flags, false);
    }
    select(&t, include_str!("../visit/lift.lsrm"), "bad", PERMIT, false);
    select(
        &t,
        include_str!("../visit/lift.lsrm"),
        "bad",
        &["--symbol-prefix", "laser_k_values__laser_"],
        false,
    );
    select(
        &t,
        &INLINE.replace("observe values", "observe values\n\tobserve values"),
        "bad",
        PERMIT,
        false,
    );
    t.write(
        "deposit.lsrk",
        &LIFT.replace("fn lift(", "fn values__lift("),
    );
    let split = include_str!("../visit/lift.lsrm").replace("arm64 lift ", "arm64 values__lift ");
    let collision = select(&t, &split, "bad", &["--symbol-prefix", "laser_k_"], false);
    assert!(
        collision.contains("reserved value observation namespace"),
        "{collision}"
    );
    t.write("deposit.lsrk", LIFT);
    let row = select(&t, INLINE, "inline", PERMIT, true);
    for s in [
        r#""observation":"values""#,
        r#""private_frame_bytes":0"#,
        "_laser_k_values__laser_lift",
        "initialized_stable_views",
    ] {
        assert!(row.contains(s), "{row}");
    }
    // A helper with the same result cannot be deleted under strict observation.
    select(
        &t,
        &MIXED.replace("\tobserve values\n", ""),
        "bad",
        &[],
        false,
    );
    let code = std::fs::read_to_string(t.0.join("inline/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write("Invalid.lean",&(code+r#"
namespace Laser.Entry.Local.Final
example : ready 1 0 (.next [.sample 0]) = false := by decide +kernel
example : ready 1 0 (.next [.arg 3]) = false := by decide +kernel
example : ready 1 0 (.next []) = false := by decide +kernel
example : ready 1 0 (.call ⟨5,1,.arg 0⟩ [] (.next [.sample 0])) = false := by decide +kernel
example : ready 1 0 (.call ⟨5,1,.sample 0⟩ [.arg 0] (.next [.sample 0])) = false := by decide +kernel
example : ready 1 0 (.read 9 (.next [.sample 0])) = false := by decide +kernel
-- Each reference is locally small. Expansion across repeated pure
-- calls exceeds the expression budget before normalization.
def double (i : Nat) : Nat → Visit
  | 0 => .next [.sample i]
  | n+1 => .call ⟨7,1,.calc .plus (.arg 0) (.arg 0)⟩ [.sample i] (double (i+1) n)
def scaled (n : Nat) : Plan := ⟨.arg 4,[.arg 4],.read 0 (double 0 n),.arg 2⟩
example : comparePlans 5 1 (scaled 8) (scaled 8) = .budget := by decide +kernel
def tree : Nat → E
  | 0 => .arg 0
  | n+1 => .choose (.arg 1) (tree n) (tree n)
example : valid 2 0 (tree 6) = true := by decide +kernel
example : valid 2 0 (tree 7) = false := by decide +kernel
end Laser.Entry.Local.Final
"#));
    t.run("lean", &["Invalid.lean"], true);
}

#[test]
fn all_cells_carries_and_short_path_matter() {
    if !ready() {
        return;
    }
    let t = Trial::new("value-both");
    t.write("deposit.lsrk", LIFT);
    deny(
        &t,
        INLINE,
        &[
            ("sub w4,w4,w11", "sub w4,w4,w9"),
            ("str w10,[x0", "str w10,[x2"),
            ("ldr w9,[x2", "ldr w9,[x0"),
            ("cmp w3,w1", "cmp w1,w3"),
            ("sub w4,w4,w11", "mov w4,w4"),
            ("mov w0,#0", "mov w0,#1"),
            ("cmp w3,w1", "stp x29,x30,[sp,#-16]!\n\t\tcmp w3,w1"),
            ("ret", "ldp x29,x30,[sp],#16\n\t\tret"),
            ("add w6,w6,#1", "add w6,w6,#2"),
        ],
    );
    // Unused physical return, correctly recomputed value. Still
    // require the retained body to implement its named definition.
    let dead = MIXED.replace("bl difference", "bl difference\n\t\tsub w11,w8,w9");
    // The visit precondition guarantees w1 != 0. Both CFG successors
    // are checked even though no dynamic call can occur in this example.
    let skipped = dead.replace(
        "bl difference\n\t\tsub",
        "cbnz w1,inline\n\t\tbl difference\n\tinline:\n\t\tsub",
    );
    assert_ne!(dead, skipped);
    select(&t, &skipped, "structural", PERMIT, true);
    let infeasible = skipped.replace("difference:\n\t\tsub", "difference:\n\t\tadd");
    assert_ne!(skipped, infeasible);
    assert!(
        select(&t, &infeasible, "infeasible", PERMIT, false).contains("retained procedure differs")
    );
    let bad = dead.replace("difference:\n\t\tsub", "difference:\n\t\tadd");
    assert_ne!(dead, bad);
    assert!(select(&t, &bad, "wrong", PERMIT, false).contains("retained procedure differs"));
    assert!(select(&t, MIXED, "one", PERMIT, true).contains(r#""private_frame_bytes":16"#));
    deny(
        &t,
        MIXED,
        &[
            ("clobber x11\n", "clobber x11,x10\n"),
            ("stp x29,x30,[sp,#-16]!", ""),
            (
                "bl difference",
                "cmp w8,#0\n\t\tbl difference\n\t\tcsel w11,w11,w11,eq",
            ),
            ("bl difference", "sub w11,w8,w9"),
        ],
    );
    // A one-visit oracle cannot see this change. Both stores and the
    // return are already determined, but the next iteration needs w5.
    t.write("deposit.lsrk", include_str!("ribbon.lsrk"));
    let ribbon = include_str!("ribbon.lsrm");
    select(&t, ribbon, "encoder", PERMIT, true);
    let stale = ribbon.replace("b visit", "mov w5,w11\n\t\tb visit");
    assert_ne!(stale, ribbon);
    let err = select(&t, &stale, "slope", PERMIT, false);
    assert!(
        err.contains("disagrees on cells, carried words or result"),
        "{err}"
    );
}

#[test]
fn conditional_update_requires_authority_and_fresh_flags() {
    if !ready() {
        return;
    }
    let t = Trial::new("value-choose");
    t.write("deposit.lsrk", REPAIR);
    select(&t, CHOOSE, "yes", PERMIT, true);
    select(&t, include_str!("branch.lsrm"), "branch", PERMIT, true);
    // Even a store of the original value is a write.
    deny(
        &t,
        CHOOSE,
        &[
            ("cmp w8,#0", "str w8,[x0,w7,uxtw #2]\n\t\tcmp w8,#0"),
            ("cmp w8,#0", ""),
            ("cmp w8,#0", "cmp w8,#0\n\t\tmov w10,w10"),
            ("cmp w8,#0", "cmp w8,#0\n\t\tb use\n\tuse:"),
            ("w9,w10,eq", "w9,w10,ne"),
            ("w4,w11,eq", "w4,w11,ne"),
            ("eor w10,w8,w5", "eor w10,w8,w4"),
            ("add w11,w4,w10", "add w11,w4,w9"),
            ("w5\n\tentry:", "w9\n\tentry:"),
        ],
    );
}
