//! @ref LLP 0049.012.004#revision — disjoint identities, including
//! repeated module names, function names, local IDs and packet slots.
use super::{STEP, Trial, build, fs, quadruple};

const CALLER: &str = r#"from "ref.lsrk" import twice

pub fn apply(x:u64)->u64:
  facets no_gc
  return twice(x:)
"#;
const BODY: &str = r#"pub fn twice(x:u64)->u64:
  facets no_gc
  return step(x:)
"#;
const FLAGS: &[&str] = &[
    "--prove-asm",
    "--model-reference",
    "old/entry.lsrk",
    "--emit-caller",
    "ref.entry.apply,ref.ref.twice,ref.twice,entry.apply",
    "--require-model-eq",
    "entry.apply=ref.entry.apply,ref.twice=ref.ref.twice",
];

fn example(label: &str) -> Trial {
    let t = Trial::new(label);
    fs::create_dir(t.0.join("old")).unwrap();
    for dir in ["", "old/"] {
        t.write(&format!("{dir}entry.lsrk"), CALLER);
        t.write(&format!("{dir}ref.lsrk"), &format!("{STEP}{BODY}"));
    }
    t.write("old/caller.lean", "unrelated, deliberately invalid text");
    t
}

fn id(receipt: &str) -> &str {
    let tail = receipt
        .split_once(r#""reference":{"entry":"entry","id":""#)
        .unwrap()
        .1;
    tail.split_once('"').unwrap().0
}

#[test]
fn frozen_identity_and_public_names_survive_reordering() {
    let t = example("reference-names");
    let base = build(&t, "base", &["--prove-asm"]);
    let proof = build(&t, "one", FLAGS);
    assert_eq!(
        fs::read(t.0.join("base/lib.a")).unwrap(),
        fs::read(t.0.join("one/lib.a")).unwrap()
    );
    // A plain, ungrouped build reports no native plan.
    assert!(!base.contains("native_blake3") && !proof.contains("native_blake3"));
    for k in ["graph_blake3", "archive_blake3"] {
        let tag = format!("\"{k}\":\"");
        let digest = base.split_once(&tag).unwrap().1.split_once('"').unwrap().0;
        assert!(proof.contains(&format!("{tag}{digest}")));
    }
    assert!(proof.contains(r#""rewrite":"Current.M_ref.F_twice.agrees""#));
    assert!(proof.contains(r#""public":"Reference.M_ref.F_twice""#));
    assert!(proof.contains(r#""native":false"#));
    assert!(proof.contains(r#""pinned":false"#));
    let pin = id(&proof);
    assert_eq!(pin.len(), 64);
    let mut flags = FLAGS.to_vec();
    flags[4] = "entry.apply,ref.entry.apply,ref.twice,ref.ref.twice";
    flags[6] = "ref.twice=ref.ref.twice,entry.apply=ref.entry.apply";
    flags.extend(["--require-model-reference-id", pin, "--open-calls"]);
    fs::rename(t.0.join("old"), t.0.join("moved")).unwrap();
    flags[2] = "moved/entry.lsrk";
    t.write(
        "entry.lsrk",
        &format!("{CALLER}\n// live source revision\n"),
    );
    let proof2 = build(&t, "two", &flags);
    assert_eq!(id(&proof2), pin);
    assert!(proof2.contains("Live.Open.M_entry.F_apply"));
    assert!(fs::read_to_string(t.0.join("two/caller.lean"))
        .unwrap().contains("Live.Open.M_ref.F_twice.binding"));
    assert!(proof2.contains(r#""pinned":true"#));
    flags[4] = "ref.ref.twice,ref.entry.apply,ref.twice,entry.apply";
    assert!(build(&t, "fail", &flags).contains("reference-id mismatch"));
    flags[4] = FLAGS[4];
    t.write(
        "moved/ref.lsrk",
        &format!("{STEP}{BODY}\n// transitive change\n"),
    );
    assert!(build(&t, "fail", &flags).contains("reference-id mismatch"));
}

#[test]
fn different_valid_programs_cannot_alias_across_graphs() {
    let t = example("reference-false");
    // Same signatures, slot numbers and registers. Both leaf proofs
    // succeed independently. The old side now computes four times x.
    t.write("old/ref.lsrk", &format!("{}{BODY}", quadruple()));
    let msg = build(&t, "fail", FLAGS);
    assert!(msg.contains("replay inconclusive"), "{msg}");
    let mut one = FLAGS.to_vec();
    one[6] = "ref.twice=ref.ref.twice";
    assert!(build(&t, "fail", &one).contains("missing live caller entry.apply"));
    one[6] = "entry.apply=ref.twice,ref.twice=ref.ref.twice";
    assert!(build(&t, "fail", &one).contains("each live caller once"));
    one[6] = "entry.apply=ref.entry.apply,entry.apply=ref.ref.twice,ref.twice=ref.ref.twice";
    assert!(build(&t, "fail", &one).contains("each live caller once"));
}

#[test]
fn unrelated_reverse_block_cannot_shift_the_selected_fixed_packet() {
    let t = example("reference-mixed");
    let reverse = include_str!("../../../../examples/direct/reverse.lsrk");
    let mixed = format!("{reverse}\n{STEP}{BODY}");
    t.write("ref.lsrk", &mixed);
    t.write("old/ref.lsrk", &mixed);
    let solo = build(&t, "solo", &["--prove-asm", "--emit-caller", "ref.twice"]);
    assert!(solo.contains(r#""packet":0,"supported":false"#));
    assert!(
        !fs::read_to_string(t.0.join("solo/caller.lean"))
            .unwrap()
            .contains("Laser.Reverse.Claim")
    );
    let proof = build(&t, "mixed", FLAGS);
    assert_eq!(proof.matches(r#""packet":0,"supported":false"#).count(), 2);
    assert_eq!(proof.matches(r#""packet":1,"supported":true"#).count(), 2);
    let lean = fs::read_to_string(t.0.join("mixed/caller.lean")).unwrap();
    assert!(lean.contains("LivePackets.P0.packet1"));
    assert!(!lean.contains("Laser.Reverse.Claim"));
    assert!(
        fs::read_to_string(t.0.join("mixed/ref.selection.lean"))
            .unwrap()
            .contains("Laser.Reverse.Claim")
    );
    let mut editing = FLAGS.to_vec();
    editing[4] = "ref.ref.pick,ref.pick";
    editing[6] = "ref.pick=ref.ref.pick";
    let failure = build(&t, "fail", &editing);
    assert!(
        failure.contains("unsupported signature or contracts"),
        "{failure}"
    );
}

#[test]
fn incomplete_reference_options_never_publish() {
    let t = example("reference-options");
    for flags in [
        &FLAGS[..5],
        &["--prove-asm", "--require-model-reference-id", "123"],
        &["--portable-blocks", "--model-reference", "old/entry.lsrk"],
        &[
            "--prove-asm",
            "--emit-caller",
            "entry.apply",
            "--require-model-eq",
            "entry.apply=ref.entry.apply",
            "--require-model-reference-id",
            "abc",
        ],
    ] {
        assert!(build(&t, "fail", flags).contains("model-reference"));
    }
    let mut flags = FLAGS.to_vec();
    flags[2] = "entry.lsrk";
    assert!(build(&t, "fail", &flags).contains("separate K entry"));
    flags[2] = FLAGS[2];
    flags.extend(["--require-model-reference-id", "bad"]);
    assert!(build(&t, "fail", &flags).contains("64 lowercase"));
}
