//! @ref LLP 0049.004#revision — a closed numeric expectation for
//! every instruction, including the producers of both accumulators.
use super::{LASER, Trial, combined, lean, oracle, replay_cases};
use laser_sunfish::blake3_hex;
use std::time::Instant;

fn prove(integrate: bool, moves: &str, pins: &str, original: Option<&str>) -> String {
    let (source, name, proof, lemma, cases, words) = if integrate {
        (
            include_str!("integrate.lsrk"),
            "integrate",
            include_str!("Integrate.lean"),
            format!("Integrate.prove {pins} rfl"),
            include_str!("oracle.rs"),
            11,
        )
    } else {
        (
            include_str!("../braid.lsrk"),
            "braid",
            include_str!("../values_proof/Braid.lean"),
            format!("Braid.ordered {pins} true"),
            include_str!("../oracle.rs"),
            19,
        )
    };
    let t = Trial::new("locals");
    t.write("body.lsrk", source);
    let arg = format!("--place-arm64={name}{moves}");
    let ask = |tail: &[&str]| {
        let mut args = vec!["query", "region", "body.lsrk", &arg];
        args.extend_from_slice(tail);
        t.run(LASER, &args, true)
    };
    let listing = ask(&["--listing"]);
    let body = ask(&["--value-input"]);
    let unit = ask(&["--value-input", "--caller", "checked"]);
    assert!(unit.starts_with(&body));
    t.write("arm.lsrm", &listing);
    assert_eq!(combined(&t, "checked"), unit);
    let common = concat!(
        include_str!("../values_proof/Common.lean"),
        include_str!("Counted.lean")
    );
    let whole = include_str!("../values_proof/Whole.lean");
    let mut expected = vec!["verified", "caller"];
    let reference = original.unwrap_or(&unit);
    let mut text = format!(
        "{reference}{common}{proof}{whole}
theorem verified : Direct.AllInputs := {lemma} (by decide +kernel)
theorem caller : Direct.ConnectedTo Whole.spec := Whole.connect verified
#print axioms verified
#print axioms caller
"
    );
    if original.is_some() {
        // The pins displaced both input bindings. Derive both
        // theorems from the previous placement and the new words.
        let status = if integrate { "" } else { ",(4,6)" };
        let lib = super::transfer::LIB
            .strip_prefix("import LaserCheck.CallerModel\n")
            .unwrap();
        let changed = super::transfer::replacement(reference, &unit);
        text += &format!(
            "{lib}{changed}
open Laser.Values Block
set_option maxHeartbeats 5000000
set_option maxRecDepth 5000
def moved : Block.Pins := [(0,1),(3,4),(9,0),(12,3){status}]
theorem change : Evidence Direct.trial Replacement.Direct.trial (bindings Direct.trial moved)
    (propose (image Direct.trial) (image Replacement.Direct.trial) Direct.trial.output) := by
  check_blocks Direct.trial Replacement.Direct.trial moved
theorem placed : Replacement.Direct.AllInputs := Block.transfer verified change
theorem outer : Replacement.Direct.ConnectedTo Whole.spec := Block.connected caller change
#print axioms change
#print axioms placed
#print axioms outer
"
        );
        expected.extend(["change", "placed", "outer"]);
    }
    let start = Instant::now();
    let expected = expected
        .iter()
        .map(|name| format!("'{name}' depends on axioms: [propext, Classical.choice, Quot.sound]"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(lean(&t, &text, None).trim(), expected);
    eprintln!(
        "{arg} {words}w {} proof {}ms",
        blake3_hex(unit.as_bytes()),
        start.elapsed().as_millis()
    );
    oracle(&t, cases);
    if moves.is_empty() {
        t.write("function", name);
        t.write("loops.rs", include_str!("loops.rs"));
        t.run(
            "rustc",
            &[
                "+1.99.1",
                "--edition=2024",
                "-O",
                "-C",
                "target-cpu=native",
                "--test",
                "loops.rs",
                "-o",
                "loops",
            ],
            true,
        );
        t.run("./loops", &[], true);
    }
    let report = replay_cases(&t, "checked", &body, &unit, words, false, &arg);
    assert!(report.contains(&format!(
        r#""region_blake3":"{}""#,
        blake3_hex(listing.as_bytes())
    )));
    unit
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn projections() {
    for (integrate, a, b) in [(false, "a", "b"), (true, "velocity", "position")] {
        let auto = prove(integrate, "", "⟨7,8,by decide,by decide,by decide⟩", None);
        let placed = prove(integrate, &format!(",{a}=x9,{b}=x12"), "Proof.first", None);
        let swapped = prove(
            integrate,
            &format!(",{a}=x12,{b}=x9"),
            "Proof.exchanged",
            None,
        );
        let displaced = prove(
            integrate,
            &format!(",{a}=x0,{b}=x3"),
            "Proof.first",
            Some(&placed),
        );
        assert_ne!(placed, displaced);
        assert!(auto != placed && auto != swapped && placed != swapped);
    }
}

#[test]
#[ignore = "pinned Lean"]
fn drift() {
    let t = Trial::new("placement-drift");
    t.write("body.lsrk", include_str!("../braid.lsrk"));
    let req = "--place-arm64=braid,a=x9,b=x12";
    let listing = t.run(
        LASER,
        &["query", "region", "body.lsrk", req, "--listing"],
        true,
    );
    let before = t.run(
        LASER,
        &[
            "query",
            "region",
            "body.lsrk",
            req,
            "--value-input",
            "--caller",
            "checked",
        ],
        true,
    );
    assert_eq!(listing.matches("eor x.a").count(), 1);
    t.write("arm.lsrm", &listing.replace("eor x.a", "add x.a"));
    let after = combined(&t, "checked");
    let other = super::transfer::replacement(&before, &after);
    let unit = format!(
        "{before}{other}{}{}",
        include_str!("../values_proof/Refute.lean"),
        include_str!("Drift.lean")
    );
    assert!(lean(&t, &unit, None).is_empty());
}
