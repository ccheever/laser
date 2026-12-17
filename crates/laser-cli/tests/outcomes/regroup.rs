//! @ref LLP 0049.012.006#revision — change the actual schedule
//! and then the source tree. The frozen caller stays untouched.
use super::{Trial, build, fs};

const SIMD: &str = include_str!("../../../../examples/crossing/boundaries/reductions/words.lsrk");
const SCALAR: &str =
    include_str!("../../../../examples/crossing/boundaries/reference/empty/words.lsrk");
const READ: &str =
    include_str!("../../../../examples/crossing/boundaries/reference/empty/read.lsrk");
const PAIR: &[&str] = &[
    "--prove-asm",
    "--model-reference",
    "old/entry.lsrk",
    "--emit-caller",
    "entry.cleared,ref.entry.cleared,words.empty,ref.words.empty",
    "--require-model-eq",
    "entry.cleared=ref.entry.cleared,words.empty=ref.words.empty",
];

fn trial(label: &str) -> Trial {
    let t = Trial::new(label);
    fs::create_dir(t.0.join("old")).unwrap();
    t.write("entry.lsrk", READ);
    t.write("old/entry.lsrk", READ);
    t.write("old/words.lsrk", SCALAR);
    t
}

#[test]
fn alternate_proof_projects_with_the_final_identity() {
    let t = trial("regroup-mixed");
    let reverse = include_str!("../../../../examples/direct/reverse.lsrk");
    t.write("words.lsrk", &format!("{reverse}\n{SIMD}"));
    let json = build(&t, "mixed", PAIR);
    assert!(json.contains(r#""regrouped_proofs":["joined"]"#));
    let full = fs::read_to_string(t.0.join("mixed/words.selection.lean")).unwrap();
    let combined = fs::read_to_string(t.0.join("mixed/caller.lean")).unwrap();
    let result = full
        .lines()
        .find(|s| s.starts_with("theorem result1_"))
        .unwrap();
    assert!(combined.contains(result));
    assert!(combined.contains("all_goals try ac_rfl"));
    assert!(!combined.contains("theorem reduction0"));
}

#[test]
fn one_reduction_for_leaf_and_callers_still_checks_both_callers() {
    let t = trial("regroup-roots");
    t.write(
        "old/words.lsrk",
        &SCALAR
            .replace("fn joined", "pub fn joined")
            .replace("block inline", "block"),
    );
    let changed = SIMD
        .replace("(a|b)|(c|d)", "(a|c)|(b|d)")
        .replace("fn joined", "pub fn joined")
        .replace("block inline", "block");
    let mut pair = PAIR.to_vec();
    pair[4] =
        "words.joined,ref.words.joined,entry.cleared,ref.entry.cleared,words.empty,ref.words.empty";
    pair[6] =
        "words.joined=ref.words.joined,entry.cleared=ref.entry.cleared,words.empty=ref.words.empty";
    t.write("words.lsrk", &changed);
    let json = build(&t, "matched", &pair);
    assert_eq!(json.matches(r#""scope":"portable_dispatch""#).count(), 1);
    assert!(json.contains(r#""operators":["bor"]"#));
    let script = fs::read_to_string(t.0.join("matched/caller.lean")).unwrap();
    assert_eq!(script.matches("theorem reduction0").count(), 1);
    assert_eq!(script.matches("reduction0,").count(), 3);
    assert!(script.contains("#print axioms reduction0"));
    t.write("words.lsrk", &changed.replace("return 1", "return 2"));
    assert!(build(&t, "fail", &pair).contains("Lean rejected generated equations"));
}

#[test]
fn wrapping_sum_does_not_lose_or_duplicate_inputs() {
    let t = trial("regroup-add");
    let plus = SCALAR.replace("orr ", "add ").replace('|', "+%");
    let changed = plus
        .replace("x1, x1, x2", "x1, x1, x3")
        .replace("x3, x3, x4", "x3, x2, x4");
    t.write("words.lsrk", &changed);
    let json = build(&t, "sum", &["--prove-asm"]);
    assert!(json.contains(r#""regrouped_proofs":["joined"]"#));
    for bad in [
        changed.replace("x3, x2, x4", "x3, x2, x2"),
        changed.replace("(c+%d)", "(c+%d)+%d"),
        plus.replace("(a+%b)", "(b-%a)")
            .replace("add x1, x1, x2", "sub x1, x1, x2"),
    ] {
        t.write("words.lsrk", &bad);
        let err = build(&t, "fail", &["--prove-asm"]);
        assert!(err.contains("Lean did not prove"), "{err}");
    }
}

#[test]
fn all_five_laws_in_one_replay() {
    let t = Trial::new("regroup-laws");
    let crossed = SCALAR
        .split_once("pub fn empty")
        .unwrap()
        .0
        .replace("block inline", "block")
        .replace("x1, x1, x2", "x1, x1, x3")
        .replace("x3, x3, x4", "x3, x2, x4");
    let mut project = String::new();
    for (op, syntax) in [
        ("orr", "|"),
        ("eor", "^"),
        ("and", "&"),
        ("add", "+%"),
        ("mul", "*%"),
    ] {
        project.push_str(
            &crossed
                .replace("fn joined", &format!("pub fn use_{op}"))
                .replace("orr ", &format!("{op} "))
                .replace('|', syntax),
        );
    }
    t.write("entry.lsrk", &project);
    let json = build(&t, "laws", &["--prove-asm"]);
    assert!(
        json.contains(r#""regrouped_proofs":["use_orr","use_eor","use_and","use_add","use_mul"]"#)
    );
}
