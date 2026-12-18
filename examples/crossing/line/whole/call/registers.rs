//! @ref LLP 0049.019.007#carry-words-in-preserved-registers
use super::{
    ABI, CONTROL, FLAGS, HIT, PLACE, Trial, common, compile, link, linked, placement, prepare,
    replay, setup,
};

const CARRY: &str = include_str!("place-carry.lsrm");
const FIT: &str = include_str!("fit-carry.lsrm");

// The unchanged spill code no longer calls a leaf that clobbers x16.
fn spill() -> String {
    PLACE.replace("x15,x16,v0", "x15,v0")
}

fn caller() -> String {
    let (_, wrapper) = ABI.split_once("    b _gold_hit").unwrap();
    format!("{}{wrapper}", include_str!("place-carry.S"))
}

fn producer() -> String {
    let (_, hit) = CONTROL.split_once(".globl _gold_hit").unwrap();
    format!(
        "{}\n.p2align 5\n.globl _gold_hit{hit}",
        include_str!("fit-carry.S")
    )
}

fn fixture() -> Option<Trial> {
    let t = setup()?;
    prepare(&t);
    common(&t);
    t.write("fit.lsrm", FIT);
    t.write("gold.S", &producer());
    t.write("place.lsrm", CARRY);
    Some(t)
}

#[test]
fn carry_and_spill_use_same_producer() {
    let Some(t) = fixture() else { return };
    let spill = spill();
    for (code, abi, bytes) in [(CARRY, caller(), 16), (spill.as_str(), ABI.to_string(), 32)] {
        t.write("place.lsrm", code);
        for before in [true, false] {
            link(&t, before, false, false, &abi);
            let image = linked(&t, HIT, true, FLAGS);
            assert!(replay(&t, &image, false, bytes, false).is_none());
            placement(&t, before);
            if bytes == 16 {
                compile(&t, "Actions", include_str!("../../../entry/Actions.lean"));
                compile(&t, "CallRoute", include_str!("CallRoute.lean"));
                let log = compile(&t, "CarryControls", include_str!("CarryControls.lean"));
                for key in ["bank", "swapped", "shortFrame", "transfer"] {
                    assert!(
                        log.contains(&format!("'Line.Edit.Joint.{key}' depends on axioms")),
                        "{log}"
                    );
                }
            }
            let log = t.run("./control", &[], true);
            assert!(log.contains("8238 comparisons passed"), "{log}");
        }
    }
}

// A direct call must reach the inspected leaf, including when
// carrying values in linker scratch registers. Never run these images.
#[test]
fn carry_refuses_a_stub_and_a_real_lost_query() {
    let Some(t) = fixture() else { return };
    for before in [true, false] {
        let stub = caller().replace("bl _gold_fit", "bl Lrelay")
            + "\nLrelay:\n    mov x16,x0\n    b _gold_fit\n";
        link(&t, before, false, false, &stub);
        let err = linked(&t, HIT, false, FLAGS);
        assert!(err.contains("caller.checked"), "{err}");
    }
    t.write("fit.lsrm", super::FIT);
    t.write("gold.S", CONTROL);
    for before in [true, false] {
        link(&t, before, false, false, &caller());
        let image = linked(&t, HIT, true, FLAGS);
        let err = replay(&t, &image, false, 16, true).unwrap();
        assert!(
            err.contains("case pos") && err.contains("unsolved goals"),
            "{err}"
        );
        placement(&t, before);
        let log = compile(&t, "Mismatch", include_str!("Mismatch.lean"));
        for key in ["lost", "witnessed", "wrongResult", "refused"] {
            assert!(
                log.contains(&format!(
                    "'Line.Edit.Joint.Mismatch.{key}' depends on axioms"
                )),
                "{log}"
            );
        }
    }
}

#[test]
fn carry_refuses_an_error_path_clobber() {
    let Some(t) = fixture() else { return };
    let code = FIT
        .replace("x15, v0", "x15, x17, v0")
        .replace("Lbadfit:\n", "Lbadfit:\n\t\tmov x17,x0\n");
    let asm = producer().replace("Lbadfit:\n", "Lbadfit:\n    mov x17,x0\n");
    t.write("gold.S", &asm);
    t.write("fit.lsrm", &code);
    for before in [true, false] {
        link(&t, before, false, false, &caller());
        let image = linked(&t, HIT, true, FLAGS);
        let err = replay(&t, &image, false, 16, true).unwrap();
        assert!(
            err.contains("case cap") && err.contains("unsolved goals"),
            "{err}"
        );
        placement(&t, before);
        let log = compile(
            &t,
            "Capacity",
            r#"import Probe
open Laser.Portable Line.Edit.Joint
theorem capacity : writer.frame.scalar 17 = true ∧
    Probe.diagnose .packed caller.ops 16 = some .capacityW1 ∧ ¬ Supplies .packed caller.ops 16 :=
  ⟨by decide +kernel,by decide +kernel,Probe.refused (by decide +kernel)⟩
#print axioms capacity
"#,
        );
        assert!(log.contains("'capacity' depends on axioms"), "{log}");
    }
}

#[test]
fn carry_rejects_an_undeclared_clobber() {
    let Some(t) = setup() else { return };
    prepare(&t);
    t.write("place.lsrm", CARRY);
    t.write(
        "fit.lsrm",
        &FIT.replace("Lbadfit:\n", "Lbadfit:\n\t\tmov x17,x0\n"),
    );
    t.write(
        "gold.S",
        &producer().replace("Lbadfit:\n", "Lbadfit:\n    mov x17,x0\n"),
    );
    for before in [true, false] {
        link(&t, before, false, false, &caller());
        let err = linked(&t, HIT, false, FLAGS);
        assert!(err.contains("undeclared clobber x17"), "{err}");
    }
}

#[path = "paired.rs"]
mod paired;
