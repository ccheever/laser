//! @ref LLP 0049.012.005#revision — order matters and equal
//! failures cannot justify an infallible borrowed entry.
use super::{Trial, build, fs};

const PROVIDER: &str = r#"fn delta(data:Slice[u64])->u64:
  unsafe asm arm64 block inline inputs x0 output x0 "ldp x1, x2, [x0]" "sub x0, x1, x2"
  facets no_gc, fuel
  certify no_alloc
  let a=data[0]
  let b=data[1]
  return a-%b

pub fn difference(data:Slice[u64])->u64:
  facets no_gc, fuel
  return delta(data:)
"#;
const ROOT: &str = r#"from "words.lsrk" import difference

pub fn result_of(data:Slice[u64])->u64:
  facets no_gc, fuel
  return difference(data:)
"#;
const FLAGS: [&str; 12] = [
    "--prove-asm",
    "--symbol-prefix",
    "trial_",
    "--codegen-group",
    "words,entry",
    "--value-result",
    "entry.result_of,words.difference",
    "--value-calls",
    "--emit-caller",
    "entry.result_of,words.difference",
    "--fixed-view",
    "entry.result_of=2,words.difference=3,entry.result_of=4",
];

fn project(tag: &str) -> Trial {
    let t = Trial::new(tag);
    t.write("entry.lsrk", ROOT);
    t.write("words.lsrk", PROVIDER);
    t
}

#[test]
fn borrowed_arrays_preserve_order_result_and_existing_errors() {
    let t = project("ordered");
    let mut flags = FLAGS.to_vec();
    flags.extend(["--require-object-leaf", "entry.fixed_2_result_of"]);
    let log = build(&t, "checked", &flags);
    for expected in [
        "Fixed.M_entry.F_result_of.N2.consume",
        "Fixed.M_entry.F_result_of.N4.total",
        "Fixed.M_words.F_difference.N3.total",
        "trial_fixed_2_result_of",
        r#""abi_verified":false"#,
        r#""linked_verified":false"#,
    ] {
        assert!(log.contains(expected), "{expected}");
    }
    let main = r#"#[path="checked/entry.rs"] mod k;
#[path="checked/words.rs"] mod provider;
fn main() {
    for (a,b) in [(1u64,5u64),(0,u64::MAX),(37,2),(0,0)] {
        let want = a.wrapping_sub(b);
        assert_eq!(k::fixed_2_result_of(&[a,b]),want);
        assert_eq!(provider::fixed_3_difference(&[a,b,4]),want);
        assert_eq!(k::fixed_4_result_of(&[a,b,0,1]),want);
        assert!(k::result_of(&[a]).is_err());
        assert!(k::value_result_of(&[]).is_err());
        assert_eq!(k::value_result_of(&[a,b,2]),Ok(want));
    }
}"#;
    t.write("app.rs", main);
    let args = ["--edition=2024", "app.rs", "-C", "link-arg=checked/lib.a"];
    t.run("rustc", &args, true);
    t.run("./app", &[], true);
    for wrong in ["&[a]", "&[a,b,7]"] {
        t.write("app.rs", &main.replace("&[a,b]", wrong));
        assert!(t.run("rustc", &args, false).contains("mismatched types"));
    }
}

#[test]
fn short_views_and_conditional_failures_refuse_publication() {
    let t = project("infallible");
    let mut flags = FLAGS;
    flags[11] = "entry.result_of=1";
    let failed = build(&t, "fail", &flags);
    assert!(failed.contains(".total unresolved at extent"), "{failed}");
    let guarded = ROOT.replace(
        "return difference(data:)",
        "let v=difference(data:)\n  return guard(x:v)",
    );
    t.write(
        "entry.lsrk",
        &format!(
            "{guarded}\nfn guard(x:u64)->u64:\n  facets no_gc, fuel\n  requires x==0\n  return x\n"
        ),
    );
    build(&t, "fallible", &flags[..10]);
    flags[11] = "entry.result_of=2";
    let failed = build(&t, "fail", &flags);
    assert!(failed.contains(".total unresolved at extent"), "{failed}");
    assert!(!t.0.join("fail").exists());
}

#[test]
fn fixed_view_requires_one_exact_binding_per_symbol() {
    let t = project("extent-names");
    for bad in [
        "entry.result_of=0",
        "entry.result_of=17",
        "entry.result_of=04",
        "entry.result_of=2,entry.result_of=2",
        "ref.entry.result_of=2",
        "other.x=2",
    ] {
        let mut flags = FLAGS;
        flags[11] = bad;
        assert!(build(&t, "fail", &flags).contains("--fixed-view"));
    }
    let mut flags = FLAGS;
    flags[9] = "words.difference";
    assert!(build(&t, "fail", &flags).contains("needs entry.result_of in --emit-caller"));
    t.write(
        "entry.lsrk",
        &format!("{ROOT}\npub fn fixed_2_result_of()->u64:\n  facets no_gc\n  return 0\n"),
    );
    let failed = build(&t, "fail", &FLAGS);
    assert!(failed.contains("symbol collision"), "{failed}");
    assert!(fs::metadata(t.0.join("fail")).is_err());
}

#[test]
fn apply_shape_facts_before_proving_independence_of_fuel() {
    let t = project("extent-loop");
    // The unrelated private name cannot compete for a public symbol.
    t.write(
        "words.lsrk",
        &format!("{PROVIDER}\nfn fixed_2_result_of(x:u64)->u64:\n  facets no_gc\n  return x\n"),
    );
    let body = ROOT.replace(
        "return difference(data:)",
        r#"if data.len==2: return difference(data:)
  return slow(data:)

fn slow(data:Slice[u64])->u64:
  facets no_gc, fuel
  var result_word:u64=0
  for i in blocks(data.len,2):
    let row=data.tail(i).take(2)
    result_word=result_word+%difference(data:row)
  return result_word"#,
    );
    t.write("entry.lsrk", &body);
    let mut flags = FLAGS;
    flags[11] = "entry.result_of=2";
    build(&t, "short", &flags);
    flags[11] = "entry.result_of=4";
    let msg = build(&t, "fail", &flags);
    assert!(msg.contains(".total unresolved at extent"), "{msg}");
}

#[test]
fn pinned_equality_does_not_imply_totality() {
    let t = project("extent-ref");
    fs::create_dir(t.0.join("old")).unwrap();
    t.write("old/entry.lsrk", ROOT);
    t.write("old/words.lsrk", PROVIDER);
    let mut flags = FLAGS[..10].to_vec();
    flags[9] = "ref.entry.result_of,entry.result_of";
    flags.extend([
        "--model-reference",
        "old/entry.lsrk",
        "--require-model-eq",
        "entry.result_of=ref.entry.result_of",
    ]);
    let old = build(&t, "equal", &flags);
    let pin = old
        .split_once(r#""reference":{"entry":"entry","id":""#)
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    flags.extend([
        "--require-model-reference-id",
        pin,
        "--fixed-view",
        "entry.result_of=2",
    ]);
    let ok = build(&t, "pinned", &flags);
    assert!(ok.contains(r#""pinned":true"#) && ok.contains("Fixed.M_entry.F_result_of.N2.total"));
    *flags.last_mut().unwrap() = "entry.result_of=1";
    let msg = build(&t, "fail", &flags);
    assert!(
        msg.contains("Fixed.M_entry.F_result_of.N1.total unresolved"),
        "{msg}"
    );
}
