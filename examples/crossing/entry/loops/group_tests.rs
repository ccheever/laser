//! @ref LLP 0049.017.012.000#several-source-steps-per-visit
use super::{Trial, fs, ready, select};

const FOUR: &str = include_str!("four.lsrm");
const SPLIT: &str = include_str!("split.lsrm");
const BAD: &str = "validate = some true\nis false";

fn wrong(t: &Trial, src: &str, old: &str, new: &str, why: &str) {
    let body = src.replacen(old, new, 1);
    assert_ne!(body, src);
    let msg = select(t, &body, "bad", &[], false);
    assert!(msg.contains(why), "{old} => {new}: {msg}");
}

#[test]
fn groups_bind_unsigned_tests_and_all_carry_parts() {
    if !ready() {
        return;
    }
    let t = Trial::new("groups");
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    select(&t, include_str!("two.lsrm"), "two", &[], true);
    select(&t, include_str!("pairs.lsrm"), "pairs", &[], true);
    select(&t, SPLIT, "split", &[], true);
    select(&t, FOUR, "four", &[], true);
    let later = FOUR.replace("cmp w1,#4", "mov w9,w1\n\t\tcmp w9,#5\n\t\tmov w9,#0");
    select(&t, &later, "later", &[], true);
    for (old, new, why) in [
        ("w2+%w5", "w2+%w2", "repeated"),
        ("w2+%w5", "w2+%w3", "overlaps"),
        ("w2+%w5", "w2+%x5", "W register"),
        ("cmp w1,#4", "cmp w1,#0", "positive immediate"),
        ("cmp w1,#4", "cmp w1,w2", "positive immediate"),
        ("b.hs full", "csel w2,w2,w2,eq\n\t\tb.hs full", "fresh cmp"),
        ("b.hs full", "b.hs full\n\t\tcsel w2,w2,w2,eq", "live nzcv"),
        ("cmp w1,#4", "cmp w1,#3", BAD),
        ("cmp w1,#4", "cmp w4,#4", BAD),
        ("b.hs full", "b.lo full", BAD),
        ("sub w1,w1,#4", "sub w1,w1,#3", BAD),
        ("add w2,w2,w5", "mov w2,w2", BAD),
        ("mov w5,#0", "mov w5,#1", BAD),
        ("add w5,w5,w10", "add w5,w5,w7", BAD),
        ("add w12,w4,#3", "add w12,w4,#2", BAD),
    ] {
        wrong(&t, FOUR, old, new, why)
    }
    // Count at the second check must include the step just executed.
    let two = include_str!("two.lsrm");
    let stale = two
        .replace("visit:\n", "visit:\n\t\tmov w5,w1\n")
        .replace("x4,x6", "x4,x5,x6");
    wrong(&t, &stale, "w7)\n\t\tcbz w1", "w7)\n\t\tcbz w5", BAD);
}

#[test]
fn ordered_edits_and_frozen_comparisons() {
    if !ready() {
        return;
    }
    let t = Trial::new("group-edit");
    t.write("deposit.lsrk", include_str!("changes.lsrk"));
    let src = include_str!("changes.lsrm");
    select(&t, src, "edits", &[], true);
    wrong(&t, src, "eor w11,w10,w8", "eor w11,w10,w9", BAD);
    wrong(&t, src, "mov w2,w8", "mov w2,w9", BAD);
    // Same results and memory, changed ordering of the first store and second read.
    let moved = src.replace(
        "str w9,[x0,w4,uxtw #2]\n\t\tadd w5,w5,w9",
        "mov w12,w4\n\t\tadd w5,w5,w9",
    );
    wrong(
        &t,
        &moved,
        "eor w11",
        "str w9,[x0,w12,uxtw #2]\n\t\teor w11",
        BAD,
    );
    t.write("deposit.lsrk", include_str!("integrate.lsrk"));
    select(&t, include_str!("stride.lsrm"), "stride", &[], true);
    let proof = fs::read_to_string(t.0.join("stride/selection.lean")).unwrap();
    // llvm-mc -triple=arm64-apple-darwin. LO +8, HS -8, then
    // signed LT/GE and inclusive LS/HI cannot decode as these guards.
    let extra = r#"
example :
    decodeWord 4 0x54000043 = some (.bound true 6) ∧
    decodeWord 4 0x54ffffc2 = some (.bound false 2) ∧
    ([0x5400004b,0x5400004a,0x54000049,0x54000048,0x54000053,0x54000002].all
      fun w => (decodeWord 4 w).isNone) = true := by decide +kernel

def doubleExpr : Nat → E
  | 0 => .arg 2
  | k+1 => let x := doubleExpr k; .calc .plus x x

example :
    Group.same (Group.plug (Group.header (Group.sums 2 [(0,[2])])) 0 (doubleExpr 7))
      (doubleExpr 7) = true ∧
    Group.same (doubleExpr 7) (doubleExpr 7) = true ∧
    Group.same (doubleExpr 8) (doubleExpr 8) = false ∧
    Group.same (.calc .plus (.arg 0) (.calc .plus (.arg 2) (.sample 0)))
      (.calc .plus (.calc .bxor (.arg 0) (.lit 0)) (.calc .plus (.arg 2) (.sample 0))) = true ∧
    Group.Frame.ready ⟨.arg 0,.arg 1,[.sample 2]⟩ 2 = false ∧
    Group.exit ⟨[], .done (.lit 0) (.lit 0), .sample 0⟩ 0
      (Group.header []) (.done (.lit 0) (.sample 0)) = false := by decide +kernel
end Laser.Entry
"#;
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Control.lean",
        &(proof
            .split_once("#print axioms projection")
            .unwrap()
            .0
            .to_owned()
            + extra),
    );
    t.run("lean", &["-DwarningAsError=true", "Control.lean"], true);
}

#[test]
fn no_events_require_progress_and_keep_one_step_compatibility() {
    if !ready() {
        return;
    }
    let t = Trial::new("group-empty");
    let source = include_str!("score.lsrk").replace(
        "\t\tlet item=cells[i]\n\t\tif item!=0: total=total+%(item^i)",
        &"\t\ttotal=total+%total\n".repeat(8),
    );
    t.write("deposit.lsrk", &source);
    let code = format!(
        "machine arm64 score abi align 32:
	clobber x0,x1,x2,x4
	iterate visit index w4 remaining w1 carry total=w2
	entry:
		mov w4,#0
	visit:
		cbz w1,done
{}		add w4,w4,#1
		sub w1,w1,#1
		b visit
	done:
		str w2,[x3]
		mov w0,#0
		ret
",
        "\t\tadd w2,w2,w2\n".repeat(8)
    );
    select(&t, &code, "old", &[], true);
    t.write(
        "deposit.lsrk",
        &source.replace(
            &"\t\ttotal=total+%total\n".repeat(8),
            "\t\ttotal=total+%1\n",
        ),
    );
    let step = code.replace(&"\t\tadd w2,w2,w2\n".repeat(8), "\t\tadd w2,w2,#1\n");
    let grouped = step
        .replace("cbz w1,done", "cmp w1,#2\n\t\tb.lo tail")
        .replace("x2,x4\n", "x2,x4,nzcv\n")
        .replace("#1\n", "#2\n")
        .replace("done:", "tail:\n\t\tcbz w1,done\n\t\tadd w2,w2,#1\n\tdone:");
    select(&t, &grouped, "group", &[], true);
    wrong(
        &t,
        &grouped,
        "add w2,w2,#2\n\t\tadd w4,w4,#2\n\t\tsub w1,w1,#2",
        "mov w4,w4",
        BAD,
    );
}

#[test]
fn conditional_groups_still_pay_for_each_path() {
    if !ready() {
        return;
    }
    let t = Trial::new("group-budget");
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    let (prefix, rest) = FOUR.split_once("\tfull:\n").unwrap();
    let (_, suffix) = rest.split_once("\tvisit:\n").unwrap();
    for n in [5, 6, 7] {
        let mut code = format!("{prefix}\tfull:\n");
        for j in 0..n {
            let sum = if j % 2 == 0 { 2 } else { 5 };
            code.push_str("\t\tterm(src: x0,i: w4,out value: w6,out result: w7)\n");
            code.push_str(&format!("\t\tadd w{sum},w{sum},w7\n\t\tadd w4,w4,#1\n"));
        }
        code.push_str(&format!("\t\tsub w1,w1,#{n}\n\tvisit:\n"));
        code.push_str(&suffix.replace("cmp w1,#4", &format!("cmp w1,#{n}")));
        let log = select(&t, &code, &format!("group{n}"), &[], n < 7);
        if n == 7 {
            assert!(log.contains("1024 path steps"), "{log}");
        }
    }
}
