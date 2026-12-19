//! @ref LLP 0049.017.012.000#several-source-steps-per-visit
use super::{Trial, fs, ready, select};

const FOUR: &str = include_str!("four.lsrm");
const SPLIT: &str = include_str!("split.lsrm");
const BAD: &str = "counted comparison refused";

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

def lastChoice := E.choose (doubleExpr 6) (doubleExpr 6) (.lit 0)

example :
    preflight ⟨[], .again advance consume [], doubleExpr 8⟩
      ⟨.again advance consume [], .again advance consume []⟩ = false ∧
    preflight ⟨[doubleExpr 8], .again advance consume [], .arg 2⟩
      ⟨.again advance consume [], .again advance consume []⟩ = false ∧
    (Group.join (.arg 0) (.again advance consume []) (.again advance (.arg 1) [])).isNone ∧
    Group.charge 256 lastChoice = some 0 ∧
    Group.charge 256 (.clip lastChoice) = none ∧
    Group.earlier 1 (.choose (.sample 1) (.lit 2) (.lit 2)) = false ∧
    Group.earlier 1 (.choose (.lit 0) (.lit 2) (.sample 1)) = false ∧
    (Group.join (.arg 0) (.again advance consume []) (.again advance consume [.arg 1])).isNone ∧
    (Group.join (.arg 0) (.write (.arg 0) (.lit 0) (.again advance consume []))
      (.write (.arg 1) (.lit 0) (.again advance consume []))).isNone ∧
    (Group.join (.arg 0) (.write (.arg 0) (.lit 0) (.again advance consume []))
      (.again advance consume [])).isNone ∧
    ((Decision.select 0 0 31 true).apply [0] [(0, .data (.arg 2))]
        (.pending (.arg 1) (some (.arg 1, 4))) Trip.test
        (fun _ flag => match flag with
          | .pending _ none => some (.done (.lit 0) (.lit 0))
          | _ => none) true).isSome := by decide +kernel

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

    // Even a preflight that always permits a candidate cannot authorize
    // an invalid entry. Keep the authored/decoded word check intact.
    let (_, rest) = proof.split_once("def clobbers : List Nat := ").unwrap();
    let clobbers = rest.lines().next().unwrap();
    let forced = proof
        .replace(
            "if verdict != some true then",
            "if false && verdict != some true then",
        )
        .replace(
            &format!("def clobbers : List Nat := {clobbers}"),
            "def clobbers : List Nat := []",
        );
    assert!(forced.contains("if false && verdict"));
    t.write("Forced.lean", &forced);
    let error = t.run("lean", &["-DwarningAsError=true", "Forced.lean"], false);
    assert!(error.contains("validate = some true\nis false"), "{error}");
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
// @ref LLP 0049.017.012.000#pure-conditional-values
fn choice_groups_pay_for_expressions_and_real_edges() {
    if !ready() {
        return;
    }
    let t = Trial::new("group-budget");
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    let (prefix, rest) = FOUR.split_once("\tfull:\n").unwrap();
    let (_, suffix) = rest.split_once("\tvisit:\n").unwrap();
    for n in [5, 6, 7, 8, 9, 10] {
        let mut code = format!("{prefix}\tfull:\n");
        for j in 0..n {
            let sum = if j % 2 == 0 { 2 } else { 5 };
            code.push_str("\t\tterm(src: x0,i: w4,out value: w6,out result: w7)\n");
            code.push_str(&format!("\t\tadd w{sum},w{sum},w7\n\t\tadd w4,w4,#1\n"));
        }
        code.push_str(&format!("\t\tsub w1,w1,#{n}\n\tvisit:\n"));
        code.push_str(&suffix.replace("cmp w1,#4", &format!("cmp w1,#{n}")));
        let log = select(&t, &code, &format!("group{n}"), &[], n < 10);
        if n == 7 {
            let proof = fs::read_to_string(t.0.join("group7/selection.lean")).unwrap();
            assert!(proof.contains("def allowSplit := false"));
        } else if n == 10 {
            assert!(log.contains(BAD), "{log}");
        }
    }
}

fn assert_mode(t: &Trial, dest: &str, expect: bool) {
    let proof = fs::read_to_string(t.0.join(dest).join("selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Mode.lean",
        &format!("{proof}\nexample : Laser.Entry.byValue = {expect} := by decide +kernel\n"),
    );
    t.run("lean", &["-DwarningAsError=true", "Mode.lean"], true);
}

#[test]
fn ordered_loads_can_precede_decisions() {
    if !ready() {
        return;
    }
    let t = Trial::new("batch");
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    let batch = include_str!("batch.lsrm");
    select(&t, batch, "batch", &[], true);
    select(&t, include_str!("lanes.lsrm"), "lanes", &[], true);
    assert_mode(&t, "lanes", true);
    // An unused read and a permutation of two live reads preserve the
    // result on valid indices, but each changes the required events.
    for (old, new) in [
        ("cmp w1,#4", "ldr w6,[x0,w4,uxtw #2]\n\t\tcmp w1,#4"),
        (
            "ldr w6,[x0,w4,uxtw #2]\n\t\tldr w9,[x0,w8,uxtw #2]",
            "ldr w9,[x0,w8,uxtw #2]\n\t\tldr w6,[x0,w4,uxtw #2]",
        ),
        ("full:\n", "full:\n\t\tldr w6,[x0,w4,uxtw #2]\n"),
        ("cmp item,#0", "cmp term,#0"),
        ("csel term,wzr,term,eq", "csel term,wzr,term,ne"),
        ("cmp w1,#4", "cmp w1,#3"),
    ] {
        wrong(&t, batch, old, new, BAD);
    }
    let branches = (0..10)
        .map(|n| format!("\t\tcbz w1,skip{n}\n\tskip{n}:\n"))
        .collect::<String>();
    wrong(
        &t,
        batch,
        "entry:\n",
        &format!("entry:\n{branches}"),
        "1024 path steps",
    );
}

#[test]
fn common_store_and_read_barrier() {
    if !ready() {
        return;
    }
    let t = Trial::new("choice-store");
    t.write("deposit.lsrk", include_str!("filters.lsrk"));
    let filters = include_str!("filters.lsrm");
    select(&t, filters, "filters", &[], true);
    assert_mode(&t, "filters", true);
    wrong(
        &t,
        filters,
        "str acc,[src,i,uxtw #2]",
        "str term,[src,i,uxtw #2]",
        BAD,
    );
    // Keep the old proof when a source choice is followed by a read.
    let k = include_str!("score.lsrk").replace(
        "\treturn total",
        "\t\tlet extra=cells[i]\n\t\ttotal=total+%extra\n\treturn total",
    );
    t.write("deposit.lsrk", &k);
    let code = include_str!("weight.lsrm").replace(
        "add w2,w7,w2",
        "add w2,w7,w2\n\t\tldr w6,[x0,w4,uxtw #2]\n\t\tadd w2,w2,w6",
    );
    select(&t, &code, "legacy", &[], true);
    assert_mode(&t, "legacy", false);
    wrong(&t, &code, "add w2,w2,w6", "add w2,w2,w7", BAD);
}

#[test]
fn nested_choices_and_real_control() {
    if !ready() {
        return;
    }
    let t = Trial::new("nested-choices");
    let src = include_str!("score.lsrk")
        .replace("if item!=0: total", "if item!=0:\n\t\t\tif i!=0: total");
    t.write("deposit.lsrk", &src);
    let weight = include_str!("weight.lsrm");
    let nested = weight.replace(
        "cmp item,#0",
        "cmp i,#0\n\t\tcsel term,wzr,term,eq\n\t\tcmp item,#0",
    );
    select(&t, &nested, "both", &[], true);
    assert_mode(&t, "both", true);
    wrong(&t, &nested, "wzr,term,eq", "wzr,term,ne", BAD);
    let mixed = include_str!("score.lsrm")
        .replace("x4,x6", "x4,x6,nzcv")
        .replace(
            "add w2,w2,w6",
            "cmp w4,#0\n\t\tcsel w6,wzr,w6,eq\n\t\tadd w2,w2,w6",
        );
    select(&t, &mixed, "mixed", &[], true);
    assert_mode(&t, "mixed", false);
    wrong(&t, &mixed, "cbz w6,skip", "cbnz w6,skip", BAD);

    // Here a conditional read keeps the outer branch real. The inner
    // update can still join, and must use the new value interpretation.
    let with_read = src
        .replace("if i!=0:", "let extra=cells[i]\n\t\t\tif i!=0:")
        .replace("(item^i)", "(extra^i)");
    t.write("deposit.lsrk", &with_read);
    let guarded = mixed.replace("eor w6,w6,w4", "ldr w6,[x0,w4,uxtw #2]\n\t\teor w6,w6,w4");
    select(&t, &guarded, "guarded", &[], true);
    assert_mode(&t, "guarded", true);
    assert!(select(&t, &mixed, "bad", &[], false).contains(BAD));

    // An inline helper with local flags cannot export a comparison.
    let local = weight.replace("add w2,w7,w2", "csel w7,wzr,w7,eq\n\t\tadd w2,w7,w2");
    assert!(select(&t, &local, "bad", &[], false).contains("live nzcv"));
}

#[test]
fn fixed_offsets_can_fit_more_contributions() {
    if !ready() {
        return;
    }
    let t = Trial::new("stable-index");
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    let (prefix, rest) = FOUR.split_once("\tfull:\n").unwrap();
    let (_, suffix) = rest.split_once("\tvisit:\n").unwrap();
    // @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
    // Reusing the simplified source index admits the previous first
    // refusal (14). The 256-node cap now stops this schedule at 17.
    for n in [10, 13, 14, 16, 17] {
        let mut code = format!("{prefix}\tfull:\n");
        for j in 0..n {
            let sum = if j % 2 == 0 { 2 } else { 5 };
            let index = if j == 0 { 4 } else { 8 };
            if j != 0 {
                code.push_str(&format!("\t\tadd w8,w4,#{j}\n"));
            }
            code.push_str(&format!(
                "\t\tterm(src: x0,i: w{index},out value: w6,out result: w7)\n\t\tadd w{sum},w{sum},w7\n"
            ));
        }
        code.push_str(&format!(
            "\t\tadd w4,w4,#{n}\n\t\tsub w1,w1,#{n}\n\tvisit:\n"
        ));
        code.push_str(&suffix.replace("cmp w1,#4", &format!("cmp w1,#{n}")));
        let log = select(&t, &code, &format!("offset{n}"), &[], n < 17);
        if n == 16 {
            let mut proof = fs::read_to_string(t.0.join("offset16/selection.lean")).unwrap();
            proof.push_str(include_str!("offset_cost.lean.in"));
            t.write(
                "lean-toolchain",
                include_str!("../../../../lean/LaserCheck/lean-toolchain"),
            );
            t.write("Cost.lean", &proof);
            t.run("lean", &["-DwarningAsError=true", "Cost.lean"], true);
        }
        if n == 17 {
            assert!(log.contains(BAD), "{log}");
        }
    }
}

#[test]
fn legacy_fallback_near_the_path_limit() {
    if !ready() {
        return;
    }
    let t = Trial::new("split-limit");
    let step = "\t\tif item!=0: total=total+%(item^i)\n";
    let k = include_str!("score.lsrk").replace(
        step,
        &format!(
            "{}\t\tlet extra=cells[i]\n\t\ttotal=total+%extra\n",
            step.repeat(6)
        ),
    );
    t.write("deposit.lsrk", &k);
    // Every select precedes an unconditional read. The old replay must
    // pay 64 times for each final move, once for each preheader move.
    // The body falls through to visit. Count the 64 prefix steps,
    // five header/exit/first-load steps, 5 * (1 + ... + 32) for
    // updates and 64 * (4 + 6) for the final read, add, IV, count
    // and copies. Total 1024. An extra prefix step disables splitting.
    let weight = "\t\tweight(item: w6,i: w4,out term: w7)\n\t\tadd w2,w7,w2\n";
    let pad = "\t\tmov w2,w2\n";
    let code = include_str!("weight.lsrm")
        .replace(
            weight,
            &format!(
                "{}\t\tldr w6,[x0,w4,uxtw #2]\n\t\tadd w2,w2,w6\n{}",
                weight.repeat(6),
                pad.repeat(6)
            ),
        )
        .replacen("\t\tb visit", &format!("{}\t\tb visit", pad.repeat(62)), 1);
    assert_eq!(code.matches("\t\tb visit").count(), 1);
    select(&t, &code, "limit", &[], true);
    assert_mode(&t, "limit", false);
    wrong(
        &t,
        &code,
        "b visit",
        "mov w2,w2\n\t\tb visit",
        "Split replay exceeds 1024 path steps",
    );
}
