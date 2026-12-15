//! @ref LLP 0043.009#experiments — one provider, two ordinary K callers.
use super::{LASER, Trial};
use laser_ir::{elaborate_source, load_k_kernel_graph, load_k_program};
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::collections::BTreeMap;

const APP: &str = r#"from "std:fmt_bytes" import to_lower_ascii
from "other.lsrk" import again
pub fn fold(b: u8) -> u8:
  return to_lower_ascii(b: b)
pub fn test_fold() -> bool:
  return fold(65)==97 and again(90)==122 and fold(255)==255
"#;
const OTHER: &str = r#"from "std:fmt_bytes" import to_lower_ascii
pub fn again(b: u8) -> u8:
  return to_lower_ascii(b)
"#;

#[test]
fn original_and_bundled_folds_match_rust_for_every_byte() {
    let t = Trial::new("bundle");
    t.write("app.lsrk", APP);
    t.write("other.lsrk", OTHER);
    t.write(
        "fmt_bytes.lsr",
        "pub fn to_lower_ascii(in b: u8) -> u8 { return 0 }",
    );
    t.write(
        "private.lsrk",
        "fn to_lower_ascii(b: u8) -> u8:\n  return 0\n",
    );
    let program = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!program.has_errors());
    assert_eq!(program.modules.len(), 3);
    let provider = &program.modules[0];
    assert_eq!(provider.name, "std.fmt_bytes");
    assert_eq!(provider.functions.len(), 1);
    let beam = elaborate_source("std.fmt_bytes", &program.k_sources[&provider.name].source);
    assert!(!beam.has_errors());
    let mut original = PilotState::new(&beam, 100_000);
    let mut caller = PilotState::new_program(&program.modules[2], &program.modules, 100_000);
    for b in 0..=255u8 {
        let result = ExecOutcome::Return(Val::Int(b.to_ascii_lowercase().into()));
        let arg = Val::Int(b.into());
        assert_eq!(
            original.eval_fn("to_lower_ascii", &mut [arg.clone()]),
            result
        );
        assert_eq!(caller.eval_fn("fold", &mut [arg]), result);
    }
    t.run(
        LASER,
        &["check", ".", "--k-modules", "--std-dir", "."],
        true,
    );
    t.run(LASER, &["test", "app.lsrk", "--std-dir", "."], true);
    for target in ["--target=native64", "--target=wasm32"] {
        t.run(LASER, &["check", "app.lsrk", target], true);
    }
    let roots = BTreeMap::from([("other".into(), OTHER.into())]);
    assert!(load_k_kernel_graph(&t.0, &roots).is_err());
}

#[test]
fn no_unknown_exports_or_ambiguous_names() {
    let t = Trial::new("bundle-errors");
    for (from, to, msg) in [
        ("std:fmt_bytes", "std:other", "unknown bundled"),
        ("to_lower_ascii", "append_bytes", "LSR0203"),
        ("to_lower_ascii(b: b)", "to_lower_ascii(x: b)", "LSR0109"),
        (
            "to_lower_ascii(b: b)",
            "to_lower_ascii(edit b: b)",
            "LSR0107",
        ),
        (
            "return to_lower",
            "let to_lower_ascii=b\n  return to_lower",
            "shadows",
        ),
        (
            "pub fn again",
            "fn to_lower_ascii(b:u8) -> u8:\n  return b\npub fn again",
            "shadows",
        ),
        (
            "import to_lower_ascii",
            "import to_lower_ascii, to_lower_ascii",
            "duplicate",
        ),
    ] {
        t.write(
            "entry.lsrk",
            &OTHER
                .replace("to_lower_ascii(b)", "to_lower_ascii(b: b)")
                .replace(from, to),
        );
        let result = t.run(LASER, &["check", "entry.lsrk"], false);
        assert!(result.contains(msg), "{result}");
    }
    t.write("entry.lsrk", OTHER);
    t.write(
        "std_fmt_bytes.lsrk",
        "pub fn other(b:u8) -> u8:\n  return b\n",
    );
    let result = t.run(LASER, &["check", ".", "--k-modules"], false);
    assert!(result.contains("conflicts"), "{result}");
}
