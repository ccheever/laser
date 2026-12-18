//! @ref LLP 0050.001.008#what-would-count-as-evidence
use super::{MAIN, Trial, compile, fixture, inspect, replay};
use std::{fs, time::Instant};

const CALL: &str = include_str!("relay.lsrm");
const EDGE: &str = include_str!("relay.S");
const FAST: &str = include_str!("bound.lsrm");
const SLOW: &str = include_str!("countdown.lsrm");
const RESULT: &str = include_str!("Second.lean");
const BODY: &str = "    cmp w0,w1
    csel w9,w0,w1,ls
    mov w0,#0
    str w9,[x2]
    ret";
const LOOP: &str = "    cmp w0,w1
    b.ls Ldone
    sub w0,w0,#1
    b _gold_bound
Ldone:
    str w0,[x2]
    mov w0,#0
    ret";

fn install(t: &Trial, worker: &str, asm: &str, source: &str) {
    let leaves = fs::read_to_string(t.0.join("leaves.S")).unwrap();
    t.write(
        "leaves.S",
        &format!("{leaves}\n.p2align 5\n.globl _gold_bound\n_gold_bound:\n{asm}\n"),
    );
    let old = fs::read_to_string(t.0.join("line.lsrk")).unwrap();
    t.write("line.lsrk", &format!("{old}\n{source}"));
    t.write("bound.lsrm", worker);
    if worker == SLOW {
        // Do not spend billions of steps in the native reference loop.
        t.write("main.c", &MAIN.replace("0x80000000,UINT32_MAX", "31,255"));
    }
}

fn source() -> String {
    include_str!("../../../entry/clamp.lsrk").replace("fn clamp(", "fn bound(")
}

fn contract(t: &Trial, image: &str) {
    replay(t, image);
    compile(t, "Use", include_str!("Use.lean"));
    compile(
        t,
        "StepsToReturn",
        include_str!("../../../entry/StepsToReturn.lean"),
    );
}

fn transfer(t: &Trial) {
    for (name, body) in [
        ("Route", include_str!("../../../entry/Route.lean")),
        ("FlagsLink", include_str!("../../../entry/FlagsLink.lean")),
        ("MatchOps", include_str!("../../../entry/MatchOps.lean")),
        ("Routes", include_str!("../../../entry/Routes.lean")),
        ("Move", include_str!("../../../entry/Move.lean")),
        (
            "Observation",
            include_str!("../../../entry/Observation.lean"),
        ),
        ("Values", include_str!("../../../entry/Values.lean")),
        (
            "SameEffects",
            include_str!("../../../entry/SameEffects.lean"),
        ),
        (
            "CarryValues",
            include_str!("../../../entry/CarryValues.lean"),
        ),
        (
            "ReplaceCall",
            include_str!("../../../entry/ReplaceCall.lean"),
        ),
    ] {
        compile(t, name, body);
    }
}

fn fast(t: &Trial) {
    let log = compile(t, "Switched", include_str!("Switched.lean"));
    assert!(log.contains("'Switched.computes' depends on axioms"));
    compile(
        t,
        "Provider",
        "import Switched\ntheorem provider : Cascade.Computes Laser.Portable.peer1 := Switched.computes\n",
    );
}

fn accepts(t: &Trial, slow: bool) -> std::time::Duration {
    let log = compile(t, "Second", RESULT);
    assert!(log.contains("'selected' depends on axioms"));
    compile(t, "Tight", include_str!("Tight.lean"));
    let request = if slow {
        "import Tight\ntheorem price : ¬ Tight 5 := fun h => Countdown.refused ((tight 5).mp h)\n"
    } else {
        "import Tight\nimport Budget\ntheorem price : Tight 5 := (tight 5).mpr fast\n"
    };
    let receipt = compile(t, "Price", &format!("{request}#print axioms price\n"));
    assert!(receipt.contains("'price' depends on axioms"));
    let start = Instant::now();
    t.run("./control", &[], true);
    start.elapsed()
}

#[test]
fn same_consumer() {
    for slow in [false, true] {
        for before in [true, false] {
            let Some(t) = fixture() else { return };
            let start = Instant::now();
            let (machine, asm) = if slow { (SLOW, LOOP) } else { (FAST, BODY) };
            install(&t, machine, asm, &source());
            let image = inspect(&t, CALL, EDGE, before, true);
            let linked = start.elapsed();
            contract(&t, &image);
            let ready = start.elapsed();
            if slow {
                let log = compile(&t, "Countdown", include_str!("Countdown.lean"));
                assert!(log.contains("'Countdown.refused' depends on axioms"));
                compile(
                    &t,
                    "Provider",
                    "import Countdown\ntheorem provider : Cascade.Computes Laser.Portable.peer1 := Countdown.computes\n",
                );
            } else {
                transfer(&t);
                fast(&t);
                compile(&t, "Budget", include_str!("Budget.lean"));
            }
            let run = accepts(&t, slow);
            let proofs = start.elapsed() - run - linked;
            eprintln!(
                "second call loop={slow} caller_first={before} inspect={linked:?} common={:?} proofs={proofs:?} run={run:?} cases=1000",
                ready - linked
            );
        }
    }
}

#[test]
fn bypass() {
    let Some(t) = fixture() else { return };
    install(&t, FAST, BODY, &source());
    let error = inspect(&t, &CALL.replace("x9,nzcv", "nzcv"), EDGE, true, false);
    assert!(error.contains("expected caller clobbers"), "{error}");
    let body = EDGE.replace("bl _gold_bound", "bl _gold_clamp");
    let error = inspect(&t, CALL, &body, true, false);
    assert!(error.contains("caller.checked"), "{error}");
    let image = inspect(&t, &CALL.replace("bl bound", "bl clamp"), &body, true, true);
    contract(&t, &image);
    let log = compile(
        &t,
        "Bypass",
        r#"import Use
open ArmBlock ArmBlock.Link Laser.Portable Cascade
theorem bypass (s : State) (ptr : s.r 2 = 508) (empty : s.result = none) (lr : ReturnLink s) :
    peer1 ∈ linkedEntries ∧ viaTo peer1 = false ∧ via = true ∧
    ∃ t, Run caller linkedEntries 2032 area (start s) t ∧ t.mem = expected s id := by
  obtain ⟨_,_,_,_,result⟩ := combined (by linked_layout) same s ptr empty lr
  exact ⟨by simp [linkedEntries],by decide +kernel,by decide +kernel,result⟩
#print axioms bypass
"#,
    );
    assert!(log.contains("'bypass' depends on axioms"));
    transfer(&t);
    fast(&t);
    rejects(&t, "bypass", "Second", RESULT, "demand", "decide");
}

fn rejects(t: &Trial, variant: &str, file: &str, src: &str, claim: &str, reason: &str) {
    let log = super::super::super::lean(t, file, src, false);
    let error = log
        .lines()
        .find(|line| line.contains(": error"))
        .expect("missing diagnostic");
    let line = error
        .strip_prefix(&format!("{file}.lean:"))
        .and_then(|s| s.split(':').next())
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap();
    let item = src
        .lines()
        .take(line)
        .filter_map(|s| s.strip_prefix("theorem "))
        .last()
        .and_then(|s| s.split_whitespace().next());
    assert_eq!(item, Some(claim), "{log}");
    assert!(error.contains(reason), "{log}");
    eprintln!("variant={variant} site=2 obligation={claim} reason={error}");
}

#[test]
fn failed_obligations() {
    let Some(t) = fixture() else { return };
    let worker = FAST
        .replace("x0,x9,nzcv", "x0,x2,x9,nzcv")
        .replace("\t\tret", "\t\tmov x2,x0\n\t\tret");
    let asm = BODY.replace("    ret", "    mov x2,x0\n    ret");
    install(&t, &worker, &asm, &source());
    let image = inspect(&t, CALL, EDGE, true, true);
    contract(&t, &image);
    transfer(&t);
    fast(&t);
    compile(
        &t,
        "BrokenPointer",
        r#"import StepsToReturn
open ArmBlock ArmBlock.Link Laser.Portable
def input : State := ⟨fun i => if i = 2 then 512 else if i = 0 then 4 else 9,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩
example : (count (Path.decodeAll peer1.words) (outputOnly peer1 512) 6 0 input).map
    (fun pair => (pair.2.result,pair.2.r 2)) = some (some 4,0) :=
  by decide +kernel
"#,
    );
    rejects(&t, "lost-x2", "Second", RESULT, "livePointer", "decide");

    let t = fixture().unwrap();
    install(
        &t,
        FAST,
        BODY,
        &source().replace("return n", "return limit"),
    );
    let image = inspect(&t, CALL, EDGE, true, true);
    contract(&t, &image);
    transfer(&t);
    fast(&t);
    compile(
        &t,
        "ChangedMeaning",
        r#"import Cascade
open Cascade Laser.Portable
example : ¬ Public peer1 := by
  intro h
  have eq := h.2.2
  cases eq
"#,
    );
    rejects(
        &t,
        "changed-source",
        "Second",
        RESULT,
        "sourceBinding",
        "mismatch",
    );

    let t = fixture().unwrap();
    install(
        &t,
        &FAST.replace("w9,value,limit,ls", "w9,limit,value,ls"),
        &BODY.replace("w9,w0,w1,ls", "w9,w1,w0,ls"),
        &source(),
    );
    let image = inspect(&t, CALL, EDGE, true, true);
    contract(&t, &image);
    transfer(&t);
    compile(
        &t,
        "Witness",
        r#"import StepsToReturn
open ArmBlock ArmBlock.Link Laser.Portable
def input : State := ⟨fun i => if i = 2 then 512 else if i = 0 then 4 else 9,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩
example : (count (Path.decodeAll peer1.words) (outputOnly peer1 512) 5 0 input).bind
    (fun pair => pair.2.result) = some 9 ∧ min (W (input.r 0)) (W (input.r 1)) = 4 :=
  by decide +kernel
"#,
    );
    rejects(
        &t,
        "reversed",
        "Switched",
        include_str!("Switched.lean"),
        "behavior",
        "unsolved goals",
    );

    // Repair the provider in place. Both authored and independently
    // assembled descriptions change. Check the consumer byte for byte.
    let fixed = fs::read_to_string(t.0.join("bound.lsrm"))
        .unwrap()
        .replace("w9,limit,value,ls", "w9,value,limit,ls");
    assert_eq!(fixed, FAST);
    t.write("bound.lsrm", &fixed);
    let fixed = fs::read_to_string(t.0.join("leaves.S"))
        .unwrap()
        .replace("w9,w1,w0,ls", "w9,w0,w1,ls");
    t.write("leaves.S", &fixed);
    for (file, expected) in [
        ("Use.lean", include_str!("Use.lean")),
        ("Cascade.lean", include_str!("Cascade.lean")),
        ("caller.S", EDGE),
        ("cascade.lsrm", CALL),
    ] {
        assert_eq!(fs::read_to_string(t.0.join(file)).unwrap(), expected);
    }
    // Discard the old proof directory for replay. No compiled imports travel.
    let fresh = fixture().unwrap();
    for file in ["line.lsrk", "bound.lsrm", "leaves.S"] {
        fs::copy(t.0.join(file), fresh.0.join(file)).unwrap();
    }
    let t = fresh;
    let image = inspect(&t, CALL, EDGE, true, true);
    contract(&t, &image);
    transfer(&t);
    fast(&t);
    compile(&t, "Budget", include_str!("Budget.lean"));
    let wide = compile(&t, "WideCall", include_str!("../../../entry/WideCall.lean"));
    assert!(wide.contains("'ArmBlock.Link.WideTrial.changed' depends on axioms"));
    assert!(wide.contains("'ArmBlock.Link.WideTrial.permissions' depends on axioms"));
    accepts(&t, false);
}
