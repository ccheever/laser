//! @ref LLP 0049.012.002#revision — keep successful substitution
//! and the independent answer separate, even across an import.
use super::{Trial, build, fs};
const LANES: &str = include_str!("../../../../examples/crossing/boundaries/lanes/lanes.lsrk");
const ROOT: &str = include_str!("../../../../examples/crossing/boundaries/lanes/read.lsrk");
const FLAGS: &[&str] = &[
    "--prove-asm",
    "--emit-caller",
    "entry.pair,lanes.checksum,entry.run",
];

fn trial(id: &str) -> Trial {
    let t = Trial::new(id);
    t.write("entry.lsrk", ROOT);
    t.write("lanes.lsrk", LANES);
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t
}

fn replay(t: &Trial, dir: &str, proof: &str, ok: bool) -> String {
    let mut model = fs::read_to_string(t.0.join(dir).join("caller.lean")).unwrap();
    model.push_str(proof);
    t.write("Check.lean", &model);
    t.run("lean", &["-DwarningAsError=true", "Check.lean"], ok)
}

#[test]
fn functional_result_of_imported_nested_loop() {
    let t = trial("caller-equations");
    let plain = build(&t, "plain", &["--prove-asm"]);
    let receipt = build(&t, "chosen", FLAGS);
    assert!(!plain.contains("caller_model"));
    assert!(!t.0.join("plain/caller.lean").exists());
    assert!(receipt.contains(r#""caller_verified":false,"linked_verified":false"#));
    assert!(receipt.contains(r#""scope":"typed_ir","substitution":"lean4""#));
    let file = |p: &str| fs::read(t.0.join(p)).unwrap();
    assert_eq!(file("chosen/lib.a"), file("plain/lib.a"));
    let digest = laser_sunfish::blake3_hex(&file("chosen/caller.lean"));
    assert!(receipt.contains(&digest));
    let obligations = concat!(
        include_str!("../../../../examples/crossing/boundaries/lanes/Carry.lean"),
        include_str!("../../../../examples/crossing/boundaries/folds/Folds.lean"),
        r#"
namespace Laser.Machine.Caller
example : entry0 (applyBlock portable) 1 [1] = none := by rfl
example : entry0 (applyBlock portable) 0 [] = none := by rfl
example : entry1 (applyBlock portable) 1 [1,2] 0 0 0 = none := by rfl
example : fn0_5 (applyBlock portable) 1 0 0 [1] = none := by rfl
end Laser.Machine.Caller
"#
    );
    let report = replay(&t, "chosen", obligations, true);
    assert!(report.contains("paired_result") && report.contains("checksum_result"));
    assert!(report.contains("delayed_result") && report.contains("exact_counts"));
    assert!(!report.contains("sorryAx"));
    // Adding a forwarding module also renumbers the other public root.
    // Neither the specification nor the proof gets an edit.
    t.write(
        "pass.lsrk",
        r#"from "lanes.lsrk" import paired

pub fn relay(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  requires data.len%4==0
  return paired(data:)
"#,
    );
    t.write(
        "entry.lsrk",
        &ROOT
            .replace(
                "delayed, paired",
                "delayed\nfrom \"pass.lsrk\" import relay",
            )
            .replace("return paired(data:)", "return relay(data:)"),
    );
    build(&t, "hop", FLAGS);
    let through = replay(&t, "hop", obligations, true);
    assert!(through.contains("exact_counts") && !through.contains("sorryAx"));
    // Even two packets with the same signature cannot trade identities.
    let source = fs::read_to_string(t.0.join("chosen/caller.lean")).unwrap();
    let swapped = source.replace("packet3_function : Nat := 7", "packet3_function : Nat := 0");
    assert_ne!(swapped, source);
    t.write("Swapped.lean", &swapped);
    assert!(
        t.run("lean", &["Swapped.lean"], false)
            .contains("packet3_function")
    );
}

#[test]
fn unchanged_helper_packets_do_not_imply_the_right_answer() {
    let t = trial("caller-projection");
    let changed = LANES.replace("d=s.d\n    t=t+%both", "d=s.c\n    t=t+%both");
    assert_ne!(LANES, changed);
    t.write("lanes.lsrk", &changed);
    build(&t, "wrong", FLAGS);
    replay(
        &t,
        "wrong",
        include_str!("../../../../examples/crossing/boundaries/folds/Counterexample.lean"),
        true,
    );
}

#[test]
fn missing_or_unsupported_caller_does_not_publish() {
    let t = trial("caller-rejected");
    t.write(
        "entry.lsrk",
        &ROOT
            .replace("import delayed, paired", "import delayed")
            .replace("return paired(data:)", "return 0"),
    );
    assert!(build(&t, "fail", FLAGS).contains("no selected block reachable from entry.pair"));
    t.write("entry.lsrk", ROOT);
    for caller in ["lanes.duo", "entry.absent", "entry.pair,entry.pair"] {
        let msg = build(&t, "fail", &["--prove-asm", "--emit-caller", caller]);
        assert!(msg.contains("--emit-caller"), "{msg}");
    }
    let msg = build(
        &t,
        "fail",
        &["--portable-blocks", "--emit-caller", "entry.pair"],
    );
    assert!(msg.contains("--emit-caller"), "{msg}");
    t.write(
        "entry.lsrk",
        &ROOT.replace("return paired(data:)", "return paired(data:)-%2"),
    );
    let msg = build(&t, "fail", FLAGS);
    assert!(msg.contains("unsupported caller arithmetic"), "{msg}");
}

// A non-prefix selection with multiple coexisting mutable products.
// The middle slot must remain one product when the cursor advances.
#[test]
fn selected_subsequence_and_product_loop_state() {
    let t = trial("caller-record");
    let added = r#"
pub fn walk(data:Slice[u64],x,y:u64)->u64:
  facets no_gc, fuel
  requires data.len==2
  var a=mix(lo:x,hi:y,data:)
  var i:u32=0
  var b=mix(lo:y,hi:x,data:)
  var c=mix(lo:y,hi:y,data:)
  while i<1:
    invariant i==0
    a=mix(lo:a.hi,hi:a.lo,data:)
    b=mix(lo:b.lo,hi:b.hi,data:)
    c=mix(lo:c.hi,hi:c.lo,data:)
    i=i+%1
  return a.lo+%b.hi+%c.lo
"#;
    t.write("lanes.lsrk", &format!("{LANES}\n{added}"));
    let flags = &[
        "--prove-asm",
        "--asm-only",
        "lanes.mix",
        "--emit-caller",
        "lanes.walk,lanes.checksum",
    ];
    let model = build(&t, "sub", flags);
    assert_eq!(model.matches(r#""packets":[0]"#).count(), 2);
    replay(
        &t,
        "sub",
        r#"
namespace Laser.Machine.Caller
set_option maxRecDepth 4096 in
example : entry0 (applyBlock machine) 2 [1,2] 3 5 = some 23 := by
  rw [entry0_equivalent]
  rfl
end Laser.Machine.Caller
"#,
        true,
    );
}

// @ref LLP 0049.012.003#automatic-comparison-trial
const ENTRIES: &str = include_str!("../../../../examples/crossing/boundaries/split/read.lsrk");
const VARIANTS: &str = include_str!("../../../../examples/crossing/boundaries/split/variants.lsrk");
const REDUCE: &str = include_str!("../../../../examples/crossing/boundaries/split/reduce.lsrk");
const COMPARE: &[&str] = &[
    "--prove-asm",
    "--emit-caller",
    "entry.pair,lanes.checksum,entry.run,entry.by_batch,entry.by_record",
    "--require-model-eq",
    "entry.by_batch=entry.pair,entry.by_record=entry.pair",
];

fn trio(id: &str) -> Trial {
    let t = trial(id);
    t.write("entry.lsrk", ENTRIES);
    t.write("variants.lsrk", VARIANTS);
    t.write("reduce.lsrk", REDUCE);
    t
}

#[test]
fn extracted_loops_reuse_the_original_count_proof() {
    let t = trio("caller-trio");
    let receipt = build(&t, "trio", COMPARE);
    for s in [
        r#""packets":[0, 3, 4]"#,
        r#""packets":[5, 6, 7]"#,
        r#""name":"reduce.duo","id":0,"packet":0"#,
        r#""name":"variants.split","id":0,"packet":0"#,
        r#""success_proved":false"#,
        r#""theorem":"model_eq1""#,
    ] {
        assert!(receipt.contains(s), "{s}");
    }
    let script = fs::read_to_string(t.0.join("trio/caller.lean")).unwrap();
    let eq = script.split_once("theorem model_eq0").unwrap().1;
    assert!(!eq.contains("fn0_6.eq_unfold")); // unrelated checksum
    assert!(
        !eq.split_once("theorem model_eq1")
            .unwrap()
            .0
            .contains("fn1_4.eq_unfold")
    );
    let proof = concat!(
        "\nopen Laser.Machine.P0\n",
        include_str!("../../../../examples/crossing/boundaries/lanes/Carry.lean"),
        include_str!("../../../../examples/crossing/boundaries/folds/Folds.lean"),
        include_str!("../../../../examples/crossing/boundaries/split/Compare.lean")
    );
    let report = replay(&t, "trio", proof, true);
    assert!(
        report.contains("step_order")
            && report.contains("consume_order")
            && report.contains("extracted_counts")
    );
    assert!(!report.contains("sorryAx"));
}

#[test]
fn wrong_projection_or_stricter_guard_cannot_publish() {
    let t = trio("caller-different");
    for (from, to, root) in [
        ("d=s.d\n", "d=s.c\n", "entry.by_record"),
        ("data.len%4==0", "data.len%8==0", "entry.by_batch"),
    ] {
        let source = VARIANTS.replacen(from, to, 1);
        assert_ne!(source, VARIANTS);
        t.write("variants.lsrk", &source);
        let names = format!("entry.pair,{root}");
        let pair = format!("{root}=entry.pair");
        let msg = build(
            &t,
            "fail",
            &[
                "--prove-asm",
                "--emit-caller",
                &names,
                "--require-model-eq",
                &pair,
            ],
        );
        assert!(
            msg.contains(&pair) && msg.contains("replay inconclusive"),
            "{msg}"
        );
    }
}

#[test]
fn imported_product_is_nominal_even_with_matching_word_layout() {
    use laser_ir::{RecordId, Ty};
    let t = trio("caller-products");
    let (graph, _) = laser_ir::load_k_selection(&t.0.join("entry.lsrk")).unwrap();
    let module = |name: &str| graph.modules.iter().find(|m| m.name == name).unwrap();
    let provider = module("reduce");
    let mut client = module("variants").clone();
    let mut import = client
        .imported_fns
        .iter()
        .find(|f| f.name == "update")
        .unwrap()
        .clone();
    assert!(provider.imported_target(&import).is_none());
    let Ty::Record(id) = import.ret_ty else {
        panic!()
    };
    let mut product = client.records[id.0 as usize].clone();
    let slot = client.records.len();
    product.id = RecordId(slot as u32);
    import.ret_ty = Ty::Record(product.id);
    client.records.push(product.clone());
    assert!(provider.imported_word_product(&client, &import).is_some());
    let mut duplicate = provider.clone();
    let mut other = provider
        .imported_word_product(&client, &import)
        .unwrap()
        .clone();
    other.id.0 = duplicate.functions.len() as u32;
    duplicate.functions.push(other);
    assert!(duplicate.imported_word_product(&client, &import).is_none());
    for i in 0..4 {
        let rec = &mut client.records[slot];
        *rec = product.clone();
        match i {
            0 => rec.defining_mod = Some("lanes".into()),
            1 => rec.name = "Other".into(),
            2 => rec.fields.swap(2, 3),
            _ => rec.fields[2].offset += 1,
        }
        assert!(provider.imported_word_product(&client, &import).is_none());
    }
}

#[test]
fn equal_failures_are_not_a_success_witness() {
    let t = trial("caller-none");
    // The selected leaf needs two words. Only an empty view may
    // enter these two bodies, so neither can ever produce a value.
    let body = r#"
pub fn empty(data:Slice[u64])->u64:
  facets no_gc, fuel
  requires data.len==0
  let s=mix(lo:0,hi:0,data:)
  return s.lo
"#;
    t.write(
        "lanes.lsrk",
        &format!("{LANES}\n{body}\n{}", body.replace("fn empty", "fn short")),
    );
    let flags = [
        "--prove-asm",
        "--asm-only",
        "lanes.mix",
        "--emit-caller",
        "lanes.empty,lanes.short",
        "--require-model-eq",
        "lanes.empty=lanes.short",
    ];
    let receipt = build(&t, "none", &flags);
    assert!(receipt.contains(r#""success_proved":false"#));
    replay(
        &t,
        "none",
        r#"
namespace Laser.Machine.Caller
example : entry1 (applyBlock machine) 1 [] = none := by
  rw [← model_eq0, entry0_equivalent]
  rfl
end Laser.Machine.Caller
"#,
        true,
    );
    for pair in [
        "lanes.empty=lanes.empty",
        "lanes.empty=lanes.short,lanes.short=lanes.empty",
        "lanes.empty=entry.missing",
    ] {
        let mut invalid = flags;
        invalid[6] = pair;
        assert!(build(&t, "fail", &invalid).contains("--require-model-eq"));
    }
    let msg = build(
        &t,
        "fail",
        &[
            "--prove-asm",
            "--require-model-eq",
            "lanes.empty=lanes.short",
        ],
    );
    assert!(msg.contains("--emit-caller"));
}

#[test]
fn public_machine_leaf_checks_the_external_view_domain() {
    let t = trial("caller-domain");
    let count = include_str!("../../../../examples/crossing/boundaries/batch/words.lsrk")
        .split_once("pub fn length")
        .unwrap()
        .0
        .replace("fn count", "pub fn count")
        .replace("block inline", "block");
    t.write("words.lsrk", &count);
    t.write(
        "entry.lsrk",
        r#"from "words.lsrk" import count

pub fn wrapper(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return count(data:)
"#,
    );
    let pair = [
        "--prove-asm",
        "--emit-caller",
        "words.count,entry.wrapper",
        "--require-model-eq",
        "words.count=entry.wrapper",
    ];
    let mut duplicate = pair.to_vec();
    duplicate.extend(["--require-model-eq", "entry.wrapper=entry.wrapper"]);
    assert!(build(&t, "fail", &duplicate).contains("duplicate --require-model-eq"));
    build(&t, "domain", &pair);
    replay(
        &t,
        "domain",
        r#"
namespace Laser.Machine.Caller
example (xs : List Word) (h : xs.length = 2^32) :
    entry0 (applyBlock machine) 1 xs = none := by
  simp [entry0, h, requireTrue]
end Laser.Machine.Caller
"#,
        true,
    );
}
