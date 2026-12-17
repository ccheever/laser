//! @ref LLP 0049.002#revision — bind each proof input to an actual
//! direct site. Only positively checked programs go to test-region.
use super::{LASER, Trial};
use std::{fs::File, process::Command, time::Instant};

const PAIR: &str = include_str!("../paired.lsrk");
const FULL: &str = include_str!("../splits/pair.lsrm");
const SHORT: &str = include_str!("../splits/clipped.lsrm");
const REFUTE: &str = include_str!("Refute.lean");
const PIN: &str = include_str!("../../../lean/LaserCheck/lean-toolchain");

fn quote(t: &Trial, source: &str, machine: &str) -> String {
    t.write("body.lsrk", source);
    t.write("arm.lsrm", machine);
    t.run(
        LASER,
        &["query", "region", "body.lsrk", "arm.lsrm", "--value-input"],
        true,
    )
}

fn combined(t: &Trial, caller: &str) -> String {
    t.run(
        LASER,
        &[
            "query",
            "region",
            "body.lsrk",
            "arm.lsrm",
            "--value-input",
            "--caller",
            caller,
        ],
        true,
    )
}

fn lean(t: &Trial, input: &str, run: Option<&str>) -> String {
    t.write("check.lean", input);
    let mut cmd = Command::new("lean");
    cmd.current_dir(&t.0)
        .env("ELAN_TOOLCHAIN", PIN.trim())
        .args(["-j2", "-M", "2048", "-DwarningAsError=true"]);
    if let Some(caller) = run {
        cmd.args(["--run", "check.lean", caller]);
    } else {
        cmd.arg("--stdin")
            .stdin(File::open(t.0.join("check.lean")).unwrap());
    }
    let path = t.0.join(if run.is_some() { "observe" } else { "proof" });
    laser_verify::lean_mask::bounded_replay(&mut cmd, &path, 65536, 45).unwrap()
}

fn oracle(t: &Trial, source: &str) {
    t.write("oracle.rs", source);
    t.run(
        "rustc",
        &[
            "+1.99.1",
            "--edition=2024",
            "-O",
            "oracle.rs",
            "-o",
            "oracle",
        ],
        true,
    );
    t.write("oracle.cases", &t.run("./oracle", &[], true));
}

fn original(unit: &str, caller: &str, pins: &str) -> String {
    let braid = caller == "checked";
    let (proof, lemma, claim) = match caller {
        "checked" => (include_str!("Braid.lean"), "Braid.prove", "AllInputs"),
        "paired" => (include_str!("Pair.lean"), "Pairs.prove false", "AllInputs"),
        "clipped" | "prefix" => (
            include_str!("Pair.lean"),
            "Pairs.prove true",
            "EqualLengths",
        ),
        _ => unreachable!(),
    };
    let common = include_str!("Common.lean");
    let extra = if braid {
        format!(
            "{}\ntheorem outer : Direct.ConnectedTo Whole.spec := Whole.connect verified",
            include_str!("Whole.lean")
        )
    } else {
        let left = caller != "paired";
        let right = caller == "clipped";
        format!(
            "{}{}{}\ntheorem outer : Direct.ConnectedTo (Split.spec {left} {right}) :=
  Split.connect {left} {right} Proof.{pins} (by decide +kernel) (by split_views)",
            include_str!("Route.lean"),
            include_str!("Connect.lean"),
            include_str!("Paths.lean")
        )
    };
    format!(
        "{unit}{common}{proof}
theorem verified : Direct.{claim} := {lemma} Proof.{pins} (by decide +kernel)
#print axioms verified
{extra}
#print axioms outer\n"
    )
}

fn pair_source() -> String {
    format!(
        "{PAIR}\n{}\n{}\n{}",
        include_str!("../splits/indexed.lsrk"),
        include_str!("../splits/clipped.lsrk"),
        include_str!("../splits/prefix.lsrk")
    )
}

fn verify(caller: &str, source: &str, listing: &str, words: usize, swapped: bool) -> String {
    let t = Trial::new("linked-values");
    let pins = if swapped { "exchanged" } else { "first" };
    let machine = if swapped {
        listing
            .replace("a = x9", "a = x12")
            .replace("b = x12", "b = x9")
    } else {
        listing.into()
    };
    let body = quote(&t, source, &machine);
    let unit = combined(&t, caller);
    assert!(unit.starts_with(&body));
    let key = laser_sunfish::blake3_hex(unit.as_bytes());
    let check = original(&unit, caller, pins);
    let start = Instant::now();
    assert_eq!(
        lean(&t, &check, None).trim(),
        "'verified' depends on axioms: [propext, Classical.choice, Quot.sound]\n'outer' depends on axioms: [propext, Classical.choice, Quot.sound]"
    );
    eprintln!(
        "{caller} {pins} {words}w {key} proof {}ms",
        start.elapsed().as_millis()
    );
    replay(&t, caller, &body, &unit, words, caller != "checked");
    key
}

fn replay(t: &Trial, caller: &str, body: &str, unit: &str, words: usize, private: bool) {
    let braid = caller == "checked";
    oracle(
        t,
        if braid {
            include_str!("../oracle.rs")
        } else {
            include_str!("../splits/oracle.rs")
        },
    );
    replay_cases(t, caller, body, unit, words, private, "arm.lsrm");
}

fn replay_cases(
    t: &Trial,
    caller: &str,
    body: &str,
    unit: &str,
    words: usize,
    private: bool,
    graph: &str,
) -> String {
    let (visits, cases) = if caller == "checked" {
        (3288, 3288)
    } else {
        (8580, 9100)
    };
    let body_key = laser_sunfish::blake3_hex(body.as_bytes());
    let key = laser_sunfish::blake3_hex(unit.as_bytes());
    let observe = include_str!("Observe.lean");
    assert_eq!(
        lean(t, &format!("{unit}{REFUTE}{observe}"), Some(caller)).trim(),
        format!("{visits}/{cases}")
    );
    let report = t.run(
        LASER,
        &[
            "test-region",
            "body.lsrk",
            graph,
            "--replay",
            "oracle.cases",
            "--caller",
            caller,
            "--exact-body",
            "--json",
        ],
        true,
    );
    for field in [
        format!(r#""value_input_blake3":"{body_key}""#),
        format!(r#""caller_value_input_blake3":"{key}""#),
        format!(r#""direct_linked_words":{words},"#),
        format!(r#""region_calls":{visits},"#),
        format!(r#""cases":{cases},"expected_cases":{cases},"#),
        r#""direct_site_checked":true"#.into(),
        r#""passed":true,"test_only":true,"proved":false,"selectable":false"#.into(),
    ] {
        assert!(report.contains(&field), "{field} absent: {report}");
    }
    if private {
        assert!(report.contains(r#""pilot_visits":65040}],"call_refinement_proved":false"#));
    } else {
        assert!(!report.contains(r#""private_calls":"#));
    }
    report
}

#[test]
#[ignore = "Darwin Arm64, pinned Lean, Rust 1.99.1 and Clang"]
fn linked() {
    let pair = pair_source();
    let mut keys = std::collections::BTreeSet::new();
    for swapped in [false, true] {
        for (caller, k, m, n) in [
            ("paired", pair.as_str(), FULL, 25),
            ("clipped", &pair, SHORT, 22),
            ("prefix", &pair, SHORT, 22),
            (
                "checked",
                include_str!("../braid.lsrk"),
                include_str!("../braid.lsrm"),
                19,
            ),
        ] {
            assert!(keys.insert(verify(caller, k, m, n, swapped)));
        }
    }
}

#[test]
#[ignore = "pinned Lean"]
fn refuted() {
    for (source, machine, proof) in [
        (PAIR.to_owned(), FULL, include_str!("Wrong.lean")),
        (PAIR.to_owned(), FULL, include_str!("Access.lean")),
        (PAIR.to_owned(), SHORT, include_str!("Short.lean")),
        (
            PAIR.replace("return a^word", "return word-%a"),
            FULL,
            include_str!("Changed.lean"),
        ),
    ] {
        let t = Trial::new("refuted");
        let unit = quote(&t, &source, machine);
        assert!(lean(&t, &format!("{unit}{REFUTE}{proof}"), None).is_empty());
    }
}

#[path = "rejections.rs"]
mod rejections;

#[path = "../transfer/tests.rs"]
mod transfer;

#[path = "../local/linked.rs"]
mod locals;

#[path = "../local/joint.rs"]
mod joint;

#[path = "../compact/tests.rs"]
mod compact;
