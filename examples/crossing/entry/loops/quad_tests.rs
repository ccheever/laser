//! @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
use super::{Trial, ready, select};

const ONE: &str = include_str!("vector.lsrm");
const TWO: &str = include_str!("duo.lsrm");
const BAD: &str = "counted comparison refused";

fn cases(name: &str, code: &str, changes: &[(&str, &str, &str)]) {
    if !ready() {
        return;
    }
    let t = Trial::new(name);
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    select(&t, code, "ok", &[], true);
    for &(old, new, why) in changes {
        let edited = code.replacen(old, new, 1);
        assert_ne!(edited, code);
        let err = select(&t, &edited, "bad", &[], false);
        assert!(err.contains(why), "{old} => {new}: {err}");
    }
}

#[test]
fn vector_slots_and_helper_aliases() {
    cases(
        "vector-frame",
        ONE,
        &[
            ("v4,nzcv", "v4,v8,nzcv", "unsupported register"),
            ("v0,v1", "v0,v0", "duplicate vector"),
            ("v1=index+", "v0=index+", "repeated"),
            ("v2=4", "v2=4 w4=0", "repeated"),
            ("v2=4", "v2=4 w3=0", "overlaps"),
            ("0,1,2,3", "0,1,2", "number of keep"),
            ("v2=4", "v2=4294967296", "keep offset"),
            ("v2=4", "v2=v0.s[2]", "require a cursor group"),
            ("v0.s[0]", "v0.s[4]", "expected lane"),
            ("v1.s[2]", "v1.h[2]", "expected vN"),
            ("mask.4s,item", "mask.4s,mask", "before definition"),
            ("eor item.16b", "eor i.16b", "undeclared register"),
            ("out mask: v4", "out mask: v1", "overlapping inline"),
            ("v3,v4,nzcv", "v3,nzcv", "missing clobber"),
        ],
    );
}

#[test]
fn vector_cut_checks_entry_full_and_tail() {
    cases(
        "vector-cut",
        ONE,
        &[
            ("movi v1.4s,#0", "mov w5,#0", BAD),
            ("v1.s[3]", "v1.s[2]", BAD),
            ("index+[0,1,2,3]", "index+[0,1,3,2]", BAD),
            ("add v1.4s,v1.4s,v2.4s", "movi v2.4s,#4", BAD),
            ("add v1.4s,v1.4s,v3.4s", "movi v3.4s,#1", BAD),
            ("v0.s[0]", "v0.s[1]", BAD),
        ],
    );
}

#[test]
fn paired_load_requires_both_halves() {
    cases(
        "vector-pair",
        TWO,
        &[
            ("v5,v6,v7", "v5,v7", "missing clobber"),
            ("q3,q6", "q3,q3", "distinct destinations"),
            ("cmp w1,#8", "cmp w1,#7", BAD),
            ("q3,q6", "q6,q3", BAD),
            ("x6,x0,w4", "x6,x3,w4", BAD),
            ("v0.4s,v0.4s,v5.4s", "v0.4s,v0.4s,v0.4s", BAD),
        ],
    );
}

#[test]
fn vector_observations_cannot_move() {
    cases(
        "vector-load",
        include_str!("eight.lsrm"),
        &[
            ("w5,w4,#4", "w5,w4,#3", BAD),
            ("add x6,x0,w5,uxtw #2", "mov w5,#0", BAD),
            ("add x6,x0,w4,uxtw #2", "mov x6,x0", BAD),
            ("bic item.16b", "and item.16b", BAD),
            ("cmeq mask.4s,item.4s", "cmeq mask.4s,i.4s", BAD),
        ],
    );
}

#[test]
fn register_subtract_reads_both_operands() {
    if !ready() {
        return;
    }
    let t = Trial::new("subtract");
    t.write("deposit.lsrk", include_str!("signal.lsrk"));
    for w in ["w", "x"] {
        let row = "sub result,lhs,rhs".to_string();
        let code = include_str!("signal.lsrm")
            .replace(
                "\tentry:",
                &format!("\tinline fn delta(lhs:{w},rhs:{w},out result:{w}):\n\t\t{row}\n\tentry:"),
            )
            .replace(
                "sub w7,w6,w2",
                &format!("delta(lhs: {w}6,rhs: {w}2,out result: {w}7)"),
            );
        select(&t, &code, w, &[], true);
        for sub in ["sub result,result,rhs", "sub result,lhs,result"] {
            let err = select(&t, &code.replace(&row, sub), "bad", &[], false);
            assert!(err.contains("before definition"), "{err}");
        }
    }
}

#[test]
fn budget_applies_after_substitution_and_extent_is_natural() {
    if !ready() {
        return;
    }
    let t = Trial::new("lane-budget");
    t.write("deposit.lsrk", include_str!("score.lsrk"));
    select(&t, ONE, "vector", &[], true);
    let mut proof = std::fs::read_to_string(t.0.join("vector/selection.lean")).unwrap();
    // Vector carries 5 words, hence its first relative lane is slot 7.
    proof.push_str(
        r#"
namespace Laser.Entry
def repeatIndex : Nat → E
  | 0 => .arg 7
  | k+1 => .calc .plus (repeatIndex k) (repeatIndex k)
def budgetTrip (k : Nat) := Trip.done (.lit 0) (repeatIndex k)
def fitsBudget (k : Nat) :=
  preflight ⟨[],budgetTrip 0,.lit 0⟩ ⟨budgetTrip 0,budgetTrip k⟩
example : Group.bounded (budgetTrip 7) = true ∧ fitsBudget 6 = true ∧
    fitsBudget 7 = false := by decide +kernel
example : SpanOK (2^32-9) 8 (2^32-1) ∧ ¬ SpanOK (2^32-8) 8 (2^32-1) := by decide +kernel
example : Group.earlier 1 (.sample 0) = true ∧
    Group.earlier 1 (.sample 1) = false := by decide +kernel
end Laser.Entry
"#,
    );
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write("Budget.lean", &proof);
    t.run("lean", &["-DwarningAsError=true", "Budget.lean"], true);
}

#[test]
fn two_independent_reductions_share_a_load() {
    use laser_pilot::{ExecOutcome, PilotState, Val};
    if !ready() {
        return;
    }
    let t = Trial::new("levels");
    let k = include_str!("levels.lsrk");
    let code = include_str!("levels.lsrm");
    t.write("deposit.lsrk", k);
    let (g, _) = laser_ir::load_k_selection(&t.0.join("deposit.lsrk")).unwrap();
    assert!(g.diagnostics.is_empty());
    let module = g.modules.iter().find(|m| m.name == "deposit").unwrap();
    let mut cases = String::new();
    for n in (0..=34).chain([63, 64, 65, 255, 256, 257, 4096]) {
        let mut state = u32::MAX;
        let pixels = (0..n)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                state
            })
            .collect::<Vec<_>>();
        for fill in [0u32, 1, 255, 0xdead1234, u32::MAX] {
            let low = pixels.iter().fold(0u32, |sum, x| sum.wrapping_add(x & 255));
            let full = pixels
                .iter()
                .fold(0u32, |sum, x| sum.wrapping_add(x | fill));
            let mut args = [
                Val::Slice(pixels.iter().map(|&x| Val::Int(x.into())).collect()),
                Val::Int(fill.into()),
            ];
            assert_eq!(
                PilotState::new_program(module, &g.modules, 2_000_000).eval_fn("levels", &mut args),
                ExecOutcome::Return(Val::Int((low ^ full).into()))
            );
            cases.push_str(&format!("{n} {fill} {}\n", low ^ full));
        }
    }
    select(&t, code, "ok", &[], true);
    t.write("cases.txt", &cases);
    t.write(
        "pixels.rs",
        r#"include!("ok/deposit.rs");
fn main() {
    let mut pixels = vec![99u32];
    let mut state = u32::MAX;
    for _ in 0..4096 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        pixels.push(state);
    }
    let before = pixels.clone();
    for row in include_str!("cases.txt").lines() {
        let args:Vec<u32> = row.split_whitespace().map(|s|s.parse().unwrap()).collect();
        assert_eq!(levels(&pixels[1..=args[0] as usize], args[1]), Ok(args[2]));
        assert_eq!(pixels,before);
    }
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "-O",
            "pixels.rs",
            "-Clink-arg=ok/lib.a",
            "-o",
            "client",
        ],
        true,
    );
    select(
        &t,
        code,
        "linked",
        &["--require-linked-entries", "client"],
        true,
    );
    t.run("./client", &[], true);
    let swapped = code.replace("v0.4s,v0.4s,v1.4s", "v0.4s,v0.4s,v3.4s");
    assert_ne!(swapped, code);
    assert!(select(&t, &swapped, "bad", &[], false).contains(BAD));
}
