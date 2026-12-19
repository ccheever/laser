//! @ref LLP 0049.017.012.000#independently-checked-labels
use super::{Trial, ready, select};

const READ: &str = include_str!("dispatch.lsrm");
const WRITE: &str = include_str!("alternate.lsrm");

pub(super) fn exercise(name: &str, source: &str, machine: &str, changes: &[(&str, &str, &str)]) {
    if !ready() {
        return;
    }
    let t = Trial::new(name);
    t.write("deposit.lsrk", source);
    select(&t, machine, "ok", &[], true);
    for &(old, new, why) in changes {
        let bad = machine.replacen(old, new, 1);
        assert_ne!(bad, machine);
        let err = select(&t, &bad, "bad", &[], false);
        assert!(err.contains(why), "{old} -> {new}: {err}");
    }
}

#[test]
fn intervals_and_facts_on_both_incoming_paths() {
    exercise(
        "blocks-reader",
        include_str!("score.lsrk"),
        READ,
        &[
            ("in 8..", "in 8..<8", "nonempty"),
            ("in 8..", "in 8..<4294967297", "nonempty"),
            ("in 8..", "in 08..", "nonempty"),
            ("iterate tail", "iterate visit", "duplicate iteration"),
            ("carry total=w2\n", "carry other=w2\n", "same locals"),
            ("carry total=w2\n", "carry total=w3\n", "overlaps"),
            ("0..<8", "0..<7", "remaining outside [0,6]"),
            ("in 8..", "in 9..", "outside [9,4294967295]"),
            (
                "add v1.4s,v1.4s,v7.4s",
                "add v1.4s,v1.4s,v2.4s",
                "keep fact",
            ),
            ("add w2,w2,w5", "add w2,w2,w2", "carried value"),
            ("b.lo tail", "b.lo visit", "undefined operands"),
            (
                "cbz w1,done",
                "ldr w6,[x0,w4,uxtw #2]\n\t\tcbz w1,done",
                "effects",
            ),
        ],
    );
}

#[test]
fn edit_cycle_changes_physical_and_logical_order() {
    exercise(
        "blocks-writer",
        include_str!("integrate.lsrk"),
        WRITE,
        &[
            ("b even", "b odd", "undefined operands"),
            ("str p,", "str next,", "effects"),
            ("str p,", "str v,", "effects"),
            (
                "edit i: w3,edit left: w1,v: w7",
                "edit i: w3,edit left: w1,v: w5",
                "overlapping",
            ),
            ("b odd", "b even", "unreachable iteration"),
        ],
    );
}

#[test]
fn forward_transfers_can_finish_at_zero() {
    let header = "index w3 remaining w1 in 0..<4294967296 carry pos=w5,speed=w4";
    let code = include_str!("integrate.lsrm")
        .replace(
            "iterate visit",
            &format!("iterate first {header}\n\titerate second {header}\n\titerate visit"),
        )
        .replace(
            "visit:",
            "first:\n\t\tb second\n\tsecond:\n\t\tb visit\n\tvisit:",
        )
        .replace("sub w1,w1,#1\n\t\tb visit", "sub w1,w1,#1\n\t\tb first");
    exercise(
        "blocks-order",
        include_str!("integrate.lsrk"),
        &code,
        &[
            (
                "second:\n\t\tb visit",
                "second:\n\t\tcbz w1,first\n\t\tb visit",
                "no progress",
            ),
            ("b second", "b visit", "unreachable iteration"),
            (
                "first:\n\t\tb second",
                "again:\n\t\tcbz w1,again\n\tfirst:\n\t\tb second",
                "cycle in public entry",
            ),
        ],
    );
}

#[test]
fn singleton_interval_and_orphan_cycle() {
    let code = include_str!("integrate.lsrm").replace("remaining w1", "remaining w1 in 0..");
    exercise(
        "block-single",
        include_str!("integrate.lsrk"),
        &code,
        &[
            ("in 0..", "in 1..", "remaining outside"),
            (
                "entry:",
                "iterate orphan index w3 remaining w1 carry speed=w4,pos=w5\n\tentry:\n\t\tb start\n\torphan:\n\t\tb orphan\n\tstart:",
                "unreachable iteration",
            ),
        ],
    );
}

#[test]
fn branch_targets_and_flags_are_local() {
    if !ready() {
        return;
    }
    let t = Trial::new("block-targets");
    t.write("deposit.lsrk", include_str!("integrate.lsrk"));
    select(&t, WRITE, "ok", &[], true);
    let bad = WRITE
        .replace("x6,x7", "x6,x7,nzcv")
        .replace("b even", "cmp w1,#1\n\t\tb even")
        .replace("even:\n\t\tcbz w1,done", "even:\n\t\tb.lo done");
    assert!(select(&t, &bad, "flags", &[], false).contains("fresh cmp"));
    let proof = std::fs::read_to_string(t.0.join("ok/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    let check = "
namespace Laser.Entry
def transfer (dst : Nat) := Trip.again (.arg 0) (.arg 1) [.arg 2] dst
example : (Group.join (.arg 3) (transfer 4) (transfer 5)).isNone := by decide +kernel
example : (Group.join (.arg 3) (transfer 4) (transfer 4)).isSome := by decide +kernel
end Laser.Entry
";
    t.write("Edges.lean", &format!("{proof}\n{check}"));
    t.run("lean", &["-DwarningAsError=true", "Edges.lean"], true);
}

#[test]
fn later_label_reads_the_current_cells() {
    let code = include_str!("reload.lsrm")
        .replace(
            "entry:",
            "iterate reload index w3 remaining w1 in 1.. carry total=w4\n\tentry:",
        )
        .replace("str w3,[", "reload:\n\t\tstr w3,[");
    exercise(
        "block-reload",
        include_str!("reload.lsrk"),
        &code,
        &[
            (
                "str w3,[x0,w3,uxtw #2]\n\t\tldr w6,[x0,w3,uxtw #2]",
                "ldr w6,[x0,w3,uxtw #2]\n\t\tstr w3,[x0,w3,uxtw #2]",
                "effects",
            ),
            (
                "str w4,[x0,w3,uxtw #2]",
                "str w3,[x0,w3,uxtw #2]",
                "effects",
            ),
        ],
    );
}

#[test]
fn diagnosis_keeps_all_other_edge_obligations() {
    // At one source step the carry matches but both counters differ.
    // At two, both counters match and only the carried value differs.
    let src = "@export_abi
pub fn count(cells:Slice[u32])->u32:
	facets no_gc, fuel
	certify no_alloc
	var total:u32=0
	for i in 0..<cells.len:
		total=total+%1
	return total
";
    let code = "machine arm64 count abi align 64:
	clobber x0,x1,x3,x4,nzcv
	iterate visit index w3 remaining w1 in 0.. carry total=w4
	entry:
		mov w3,#0
		mov w4,#0
	visit:
		cmp w1,#2
		b.lo tail
		add w3,w3,#2
		sub w1,w1,#2
		add w4,w4,#2
		b visit
	tail:
		cbz w1,done
		add w4,w4,#1
	done:
		str w4,[x2]
		mov w0,#0
		ret
";
    exercise(
        "block-align",
        src,
        code,
        &[
            ("add w4,w4,#2", "add w4,w4,#1", "carried value"),
            ("add w3,w3,#2", "add w3,w3,#1", "failed index"),
        ],
    );
}

#[test]
fn live_but_wrong_targets_and_registers() {
    exercise(
        "block-stair",
        include_str!("score.lsrk"),
        include_str!("stair.lsrm"),
        &[
            // Tail reads only defined scalar words here. The unconsumed
            // interval and unreduced vectors do not fit its declaration.
            ("b.hs wide", "b.hs tail", "to pc"),
            (
                "add v5.4s,v5.4s,v18.4s",
                "add v5.4s,v5.4s,v17.4s",
                "carried value",
            ),
            ("in 0..<16", "in 0..<15", "remaining outside"),
        ],
    );
    exercise(
        "block-tones",
        include_str!("tones.lsrk"),
        include_str!("tones.lsrm"),
        &[
            (
                "add v3.4s,v3.4s,v6.4s",
                "add v3.4s,v3.4s,v5.4s",
                "multiple transfers at pc 9",
            ),
            ("add w5,w5,w7", "add w5,w5,w6", "carried value"),
            ("orr w5,w5,w6", "eor w5,w5,w6", "result"),
        ],
    );
}
