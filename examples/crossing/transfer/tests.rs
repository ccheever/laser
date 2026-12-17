//! @ref LLP 0049.003#proposed-test — reuse the existing proofs with two
//! full compiler questions and only the new assignments as hints.
use super::{FULL, SHORT, Trial, combined, lean, original, pair_source, quote, replay};
use std::time::Instant;

pub(super) const LIB: &str = include_str!("../../../lean/LaserCheck/LaserCheck/BlockTransfer.lean");

// Both questions include the models. Require identical text outside
// the two inputs, then put the second pair under its own namespace.
pub(super) fn replacement(old: &str, new: &str) -> String {
    let (mut a, mut b) = (old, new);
    let mut out = String::from("\nnamespace Replacement\n");
    for _ in 0..2 {
        let open = "\nnamespace Direct\n";
        let close = "\nend Direct\n";
        let (left, x) = a.split_once(open).unwrap();
        let (right, y) = b.split_once(open).unwrap();
        assert_eq!(left, right);
        let (defs, tail) = y.split_once(close).unwrap();
        out.push_str(&format!("{open}{defs}{close}"));
        a = x.split_once(close).unwrap().1;
        b = tail;
    }
    assert_eq!(a, b);
    out.push_str("\nend Replacement\n");
    out
}

fn compare(caller: &str, source: &str, old: &str, new: &str, pins: &str, words: usize) {
    let t = Trial::new("transfer");
    let first = quote(&t, source, old);
    let base = combined(&t, caller);
    assert!(base.starts_with(&first));
    let body = quote(&t, source, new);
    let unit = combined(&t, caller);
    assert!(unit.starts_with(&body));
    assert_ne!(first, body);
    prove(&t, caller, &base, &unit, pins, words, None);
    replay(&t, caller, &body, &unit, words, caller == "paired");
}

pub(super) fn prove(
    t: &Trial,
    caller: &str,
    base: &str,
    unit: &str,
    pins: &str,
    words: usize,
    additional: Option<(&str, &str)>,
) {
    let changed = replacement(base, unit);
    let lemma = original("", caller, "first");
    let lib = LIB.strip_prefix("import LaserCheck.CallerModel\n").unwrap();
    let (domain, spec) = match caller {
        "checked" => ("AllInputs", "Whole.spec"),
        "paired" => ("AllInputs", "(Split.spec false false)"),
        "prefix" => ("EqualLengths", "(Split.spec true false)"),
        "clipped" => ("EqualLengths", "(Split.spec true true)"),
        _ => unreachable!(),
    };
    let mut names = vec!["verified", "outer", "change", "inner", "caller"];
    let extra = if let Some((name, code)) = additional {
        names.push(name);
        format!("{code}\n#print axioms {name}")
    } else {
        String::new()
    };
    let text = format!(
        "{base}{lib}{changed}
section
{lemma}
end
open Laser.Values Block
set_option maxHeartbeats 4000000
set_option maxRecDepth 4000
example : Direct.trial.words ≠ Replacement.Direct.trial.words := by decide +kernel
def pins : Block.Pins := {pins}
theorem change : Evidence Direct.trial Replacement.Direct.trial (bindings Direct.trial pins)
    (propose (image Direct.trial) (image Replacement.Direct.trial) Direct.trial.output) := by
  check_blocks Direct.trial Replacement.Direct.trial pins
theorem inner : Replacement.Direct.{domain} := Block.transfer verified change
theorem caller : Replacement.Direct.ConnectedTo {spec} := Block.connected outer change
#print axioms change
#print axioms inner
#print axioms caller
{extra}
"
    );
    let start = Instant::now();
    let expected = names
        .into_iter()
        .map(|name| format!("'{name}' depends on axioms: [propext, Classical.choice, Quot.sound]"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(lean(t, &text, None).trim(), expected);
    eprintln!(
        "{caller} {words}w {} proof {}ms",
        laser_sunfish::blake3_hex(unit.as_bytes()),
        start.elapsed().as_millis()
    );
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn changed() {
    let pair = pair_source();
    for caller in ["clipped", "prefix"] {
        compare(
            caller,
            &pair,
            SHORT,
            include_str!("inline.lsrm"),
            "[(9,10),(12,8)]",
            18,
        );
    }
    compare(
        "paired",
        &pair,
        FULL,
        include_str!("helper.lsrm"),
        "[(5,13),(6,14),(9,10),(12,8)]",
        25,
    );
    compare(
        "checked",
        include_str!("../braid.lsrk"),
        include_str!("../braid.lsrm"),
        include_str!("shift.lsrm"),
        "[(9,10),(12,8)]",
        19,
    );
}

#[test]
#[ignore = "pinned Lean"]
fn refusals() {
    let t = Trial::new("no-transfer");
    quote(&t, &pair_source(), FULL);
    let base = combined(&t, "paired");
    let lib = LIB.strip_prefix("import LaserCheck.CallerModel\n").unwrap();
    let mut text = format!("{base}{lib}");
    text.push_str(concat!(
        include_str!("../values_proof/Common.lean"),
        include_str!("../values_proof/Pair.lean"),
        include_str!("../values_proof/Refute.lean"),
        include_str!("../values_proof/Wrong.lean"),
        include_str!("../values_proof/Access.lean"),
        include_str!("Refusals.lean"),
    ));
    assert!(lean(&t, &text, None).is_empty());
}
