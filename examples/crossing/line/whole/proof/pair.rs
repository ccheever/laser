//! @ref LLP 0049.019.006#revised-experiment — never execute an altered image.
use super::{CONTROL, LASER, NAMES, SPEC, Trial, compile, link, linked, setup};

const HIT: &str = include_str!("../hit-inline.lsrm");
const FIT: &str = include_str!("../fit-inline.lsrm");
const ALSO: &[&str] = &["--also-entry", "fit.lsrm", "--with-labels"];

fn load(t: &Trial, image: &str) {
    for (name, src) in [
        ("Image", image),
        ("Names", NAMES),
        ("Nested", include_str!("../../../entry/Nested.lean")),
        ("Effects", include_str!("../../../entry/Effects.lean")),
        ("ArmEdit", include_str!("../../../entry/ArmEdit.lean")),
        ("Path", include_str!("../../../entry/Path.lean")),
        ("Trace", include_str!("../../../entry/Trace.lean")),
        ("Wide", include_str!("../../../entry/Wide.lean")),
        ("Sample", include_str!("Sample.lean")),
        ("Delivery", include_str!("../../../entry/Delivery.lean")),
    ] {
        compile(t, name, src);
    }
}

#[test]
fn linked_pair_follows_each_role_and_requires_one_image() {
    let Some(t) = setup() else { return };
    t.write("fit.lsrm", FIT);
    let invalid = |flags: &[&str], message: &str| {
        let mut args = vec![
            "query",
            "entry",
            "line.lsrk",
            "fit.lsrm",
            "--also-entry",
            "hit.lsrm",
        ];
        args.extend_from_slice(flags);
        let log = t.run(LASER, &args, false);
        assert!(log.contains(message), "{log}");
    };
    invalid(
        &["--with-source", "--proof-input"],
        "requires --with-source",
    );
    invalid(
        &["--require-linked-entries", "control"],
        "requires --with-source",
    );
    invalid(&["--also-entry", "hit.lsrm"], "8 distinct");
    let mut extra = Vec::new();
    for name in ["a", "b", "c", "d", "e", "f", "g", "h"] {
        extra.extend(["--also-source", name]);
    }
    invalid(&extra, "8 distinct");
    link(&t, CONTROL);
    t.write("hit.lsrm", HIT);
    let log = linked(&t, FIT, false, ALSO);
    assert!(log.contains("primary cannot also"), "{log}");
    let log = linked(
        &t,
        HIT,
        false,
        &["--also-source", "fit", "--also-entry", "fit.lsrm"],
    );
    assert!(log.contains("duplicate companion"), "{log}");
    let other = linked(&t, FIT, true, &["--also-entry", "hit.lsrm"]);
    let log = compile(&t, "Image", &other);
    assert!(
        log.contains("'Laser.Dispatch.Peer0.destinations17'"),
        "{log}"
    );
    assert!(!other.contains("machineLabels"));
    let bad = HIT.replace("cmp used,#8", "cmp used,#9");
    t.write("hit.lsrm", &bad);
    let log = linked(&t, FIT, false, &["--also-entry", "hit.lsrm"]);
    assert!(log.contains("linked _gold_hit differs at word 4"), "{log}");
    assert!(linked(&t, &bad, false, ALSO).contains("linked _gold_hit differs at word 4"));

    // Identical dispatch PCs in two companions must prove against
    // distinct declarations. Keep local assembler labels private.
    let (_, body) = SPEC.split_once("pub fn hit(").unwrap();
    t.write(
        "line.lsrk",
        &format!("{SPEC}\n@export_abi\npub fn other({body}"),
    );
    t.write("hit.lsrm", HIT);
    t.write("other.lsrm", &HIT.replacen("arm64 hit ", "arm64 other ", 1));
    let (_, asm) = CONTROL.split_once("_gold_hit:").unwrap();
    let copy = asm.replace('L', "Lcopy");
    link(
        &t,
        &format!("{CONTROL}\n.p2align 5\n.globl _gold_other\n_gold_other:{copy}"),
    );
    let three = linked(
        &t,
        FIT,
        true,
        &[
            "--also-entry",
            "hit.lsrm",
            "--also-entry",
            "other.lsrm",
            "--with-labels",
        ],
    );
    let log = compile(&t, "Image", &three);
    for peer in ["Peer0", "Peer1"] {
        assert!(
            log.contains(&format!("'Laser.Dispatch.{peer}.destinations17'")),
            "{log}"
        );
    }
}

#[test]
fn linked_pair_carries_every_position_and_rejects_a_late_clobber() {
    let Some(t) = setup() else { return };
    link(&t, CONTROL);
    t.write("fit.lsrm", FIT);
    let image = linked(&t, HIT, true, ALSO);
    for (name, src) in [
        ("ArmBlock", include_str!("../../../entry/ArmBlock.lean")),
        ("Frame", include_str!("../../../entry/Frame.lean")),
        ("Prefix", include_str!("../Prefix.lean")),
        ("Window", include_str!("Window.lean")),
        ("Shape", include_str!("Shape.lean")),
        ("Dispatch", include_str!("Dispatch.lean")),
        ("Tail", include_str!("Tail.lean")),
        ("Tiny", include_str!("Tiny.lean")),
        ("Hit", include_str!("Hit.lean")),
    ] {
        compile(&t, name, src);
    }
    let replay = |input: &str| {
        load(&t, input);
        for (name, src) in [
            ("Bridge", include_str!("../../../entry/Bridge.lean")),
            ("Linked", include_str!("Linked.lean")),
            ("Source", include_str!("Source.lean")),
            ("Batch", include_str!("Batch.lean")),
            ("Advance", include_str!("Advance.lean")),
            ("Compose", include_str!("Compose.lean")),
            ("Joint", include_str!("Joint.lean")),
            ("Lines", include_str!("Lines.lean")),
            ("HandoffChecks", include_str!("HandoffChecks.lean")),
        ] {
            let log = compile(&t, name, src);
            let theorems: &[&str] = match name {
                "Joint" => &["join", "forward"],
                "Lines" => &["full", "scaled", "resumed", "rejected"],
                "HandoffChecks" => &["wrong", "staleLine", "slots"],
                _ => &[],
            };
            for item in theorems {
                assert!(
                    log.contains(&format!("'Line.Edit.Joint.{item}' depends on axioms")),
                    "{log}"
                );
            }
        }
        compile(
            &t,
            "Positions",
            r#"import Delivery
open Laser.Portable
example : (linked "fit").location? "Ldone" = some 116 ∧
    (linked "hit").location? "step[3]" = some 82 := by decide +kernel
example : placedEntries [mainEntry,{peer0 with origin := mainEntry.origin}] = false ∧
    placedEntries [mainEntry,{peer0 with offset := mainEntry.offset}] = false := by decide +kernel
"#,
        );
        let address = compile(
            &t,
            "Origins",
            "import Image\nopen Laser.Portable\n#eval mainEntry.origin\n#eval peer0.origin\n",
        );
        let values: Vec<_> = address.lines().map(|s| s.parse::<u64>().unwrap()).collect();
        assert_eq!(values.len(), 2);
        values
    };
    let first = replay(&image);
    link(
        &t,
        &CONTROL.replacen("_gold_fit:", ".space 64\n_gold_fit:", 1),
    );
    let shifted = linked(&t, HIT, true, ALSO);
    let words = |s: &str| {
        s.lines()
            .filter(|l| l.starts_with("def words :"))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(words(&image).len(), 2);
    assert_eq!(words(&image), words(&shifted));
    let second = replay(&shifted);
    assert_ne!(first[0], second[0]);
    assert_ne!(first[1], second[1]);
    // The fit slot is still correct and x8 is a declared clobber.
    // A matching edited image must lose the stronger register contract.
    let late = FIT.replacen("str x8, [x6]", "str x8, [x6]\n\t\tmov x8, #0", 1);
    t.write("fit.lsrm", &late);
    let log = linked(&t, HIT, false, ALSO);
    assert!(log.contains("linked _gold_fit differs at word"), "{log}");
    link(
        &t,
        &CONTROL.replacen("str x8, [x6]", "str x8, [x6]\n    mov x8, #0", 1),
    );
    let extra = "\n@export_abi\npub fn extra(x:u32) -> u32:\n  facets no_gc, fuel\n  certify no_alloc\n  return x\n";
    t.write("line.lsrk", &format!("{SPEC}{extra}"));
    let moved = linked(
        &t,
        HIT,
        true,
        &["--also-entry", "fit.lsrm", "--also-source", "extra"],
    );
    assert!(moved.contains("def peer0 : LinkedEntry := ⟨other1,"));
    load(&t, &moved);
    compile(
        &t,
        "Late",
        r#"import Delivery
import Sample
open Laser.Portable Line.Visit ArmBlock
def fit := linked "fit"
def start := {exactFit.env with origin := fit.origin}
def check (post : State → Bool) := Wide.checkWith post fit.words (pack 48 1176)
  (exactFit.records 48) start 0 exactFit.args []
set_option maxRecDepth 16384
set_option maxHeartbeats 4500000
example : check (fun _ => true) = true ∧
    check (fun u => decide (X (u.r 8) = pack 48 1176)) = false := by decide +kernel
"#,
    );
}
