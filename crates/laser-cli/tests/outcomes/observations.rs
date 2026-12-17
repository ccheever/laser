//! @ref LLP 0049.012.007#revision — a branch can agree without
//! granting permission to replace the word it observed.
use super::{Trial, build, fs};

const WIDEN: &str =
    include_str!("../../../../examples/crossing/boundaries/observations/words.lsrk");
const OR: &str =
    include_str!("../../../../examples/crossing/boundaries/reference/empty/words.lsrk");
const READ: &str =
    include_str!("../../../../examples/crossing/boundaries/reference/empty/read.lsrk");
const TALLY: &str = include_str!("../../../../examples/crossing/boundaries/extent/tally.lsrk");
const FLAGS: &[&str] = &[
    "--prove-asm",
    "--model-reference",
    "old/entry.lsrk",
    "--emit-caller",
    "entry.cleared,ref.entry.cleared,entry.tally,ref.entry.tally",
    "--require-model-eq",
    "entry.cleared=ref.entry.cleared,entry.tally=ref.entry.tally",
];

fn view(label: &str) -> Trial {
    let t = Trial::new(label);
    fs::create_dir(t.0.join("old")).unwrap();
    let body = format!("{READ}{TALLY}");
    t.write("entry.lsrk", &body);
    t.write("old/entry.lsrk", &body);
    t.write("old/words.lsrk", OR);
    t.write("words.lsrk", WIDEN);
    t
}

#[test]
fn zero_equivalence_across_a_loop_import_and_short_input() {
    let t = view("observe-loop");
    let report = build(&t, "out", FLAGS);
    assert_eq!(
        report
            .matches(r#""scope":"zero_branch","raw_equality":false"#)
            .count(),
        1
    );
    assert_eq!(
        report
            .matches(r#""scope":"typed_ir","result":"option""#)
            .count(),
        2
    );
    let mut model = fs::read_to_string(t.0.join("out/caller.lean")).unwrap();
    assert_eq!(model.matches("theorem zeroTest0 ").count(), 1);
    assert!(model.contains("#print axioms zeroTest0"));
    model.push_str(
        r#"
namespace Laser.Machine.Caller
example : Live.fn0_0 k 0 [256,256,256,256] = some 2 := by rfl
example : fn0_0 k 0 [256,256,256,256] = some 256 := by rfl
example : Current.M_entry.F_cleared 0 [1,2,3] = none := by rfl
example : Current.M_entry.F_tally 0 [1,2,3,4] = none := by rfl
example : Current.M_entry.F_tally 3 [1,2,3,4,0,0,0,0] = some 1 := by rfl
end Laser.Machine.Caller
"#,
    );
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write("Test.lean", &model);
    t.run("lean", &["-DwarningAsError=true", "Test.lean"], true);
}

#[test]
fn disagreeing_consumer_or_escaping_word_refuses_publication() {
    let t = view("observe-leak");
    for (reference, candidate) in [
        (OR.to_owned(), WIDEN.replace("return 1", "return 7")),
        (leak(OR), leak(WIDEN)),
    ] {
        t.write("old/words.lsrk", &reference);
        t.write("words.lsrk", &candidate);
        let msg = build(&t, "fail", FLAGS);
        assert!(msg.contains("Lean rejected generated equations"), "{msg}");
        assert!(
            msg.contains("model_eq0: exact caller equality unresolved after zero test"),
            "{msg}"
        );
    }
}

fn leak(src: &str) -> String {
    src.replace(
        "if joined(data:)==0: return 1\n  return 0",
        "let v=joined(data:)\n  if v==0: return 1\n  return v",
    )
}

#[test]
fn scalar_nonzero_selects_captured_values() {
    let t = Trial::new("observe-scalar");
    t.write(
        "entry.lsrk",
        r#"from "pick.lsrk" import direct

pub fn choose(a,b,yes,no:u64)->u64:
  facets no_gc, fuel
  return direct(a:,b:,yes:,no:)
"#,
    );
    t.write("pick.lsrk", r#"fn either(a,b:u64)->u64:
  unsafe asm arm64 block inline inputs x0 x1 output x0 "orr x0, x0, x1"
  facets no_gc, fuel
  certify no_alloc
  return a|b

fn total(a,b:u64)->u64:
  unsafe asm arm64 block inline inputs v0.d[0] v0.d[1] output x1 "uaddlv h2, v0.16b" "umov w1, v2.h[0]"
  facets no_gc, fuel
  certify no_alloc
  return u8x8_sum(a)+%u8x8_sum(b)

pub fn direct(a,b,yes,no:u64)->u64:
  facets no_gc, fuel
  if either(a:,b:)!=0: return yes
  return no

pub fn alternate(a,b,yes,no:u64)->u64:
  facets no_gc, fuel
  if total(a:,b:)==0: return no
  return yes
"#);
    let proof = build(
        &t,
        "out",
        &[
            "--prove-asm",
            "--emit-caller",
            "pick.alternate,pick.direct",
            "--require-model-eq",
            "pick.alternate=pick.direct",
        ],
    );
    assert!(proof.contains(r#""scope":"zero_branch""#));
}

#[test]
fn zero_observation_and_exact_regrouping_compose_in_one_caller() {
    let t = view("observe-both");
    let simd = include_str!("../../../../examples/crossing/boundaries/reductions/words.lsrk");
    let crossed = simd.replace("(a|b)|(c|d)", "(a|c)|(b|d)");
    let combine = |branch: &str, result: &str| {
        let extra = result
            .split_once("pub fn empty")
            .unwrap()
            .0
            .replace("joined", "full");
        format!(
            "{extra}{}",
            branch.replace("return 0", "return full(data:)")
        )
    };
    t.write("words.lsrk", &combine(WIDEN, &crossed));
    t.write("old/words.lsrk", &combine(OR, OR));
    let report = build(&t, "both", FLAGS);
    assert!(report.contains(r#""scope":"zero_branch""#));
    assert!(report.contains(r#""scope":"portable_dispatch""#));
    // Reusing the branch's weaker result at the second call would be wrong.
    t.write(
        "words.lsrk",
        &WIDEN.replace("return 0", "return joined(data:)"),
    );
    assert!(build(&t, "fail", FLAGS).contains("model_eq0: exact caller equality unresolved"));
}

#[test]
fn unchanged_mixed_branches_need_no_observation_rewrite() {
    let t = view("observe-unchanged");
    let other = OR
        .split_once("pub fn empty")
        .unwrap()
        .0
        .replace("joined", "full");
    let two = format!(
        "{other}{}",
        WIDEN.replace("return 0", "if full(data:)==0: return 2\n  return 0")
    );
    t.write("words.lsrk", &two);
    t.write("old/words.lsrk", &two);
    let report = build(&t, "same", FLAGS);
    assert!(!report.contains("zero_branch"));
}
