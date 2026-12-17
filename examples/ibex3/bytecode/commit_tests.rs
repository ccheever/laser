//! @ref LLP 0047.010.002#revision — the resource and value theorems
//! share one image. Never link a mutated image or select a solver here.
use super::*;

const MODEL: &str = include_str!("../../direct/BlockStep.lean");
const UPDATE: &str = include_str!("Update.lean");
const END: &str = "#print axioms checked\nend Laser.RegionCredits\n";

#[test]
#[ignore = "replays six separate Lean certificates for the Ibex3 solver"]
fn lean_machine_updates_on_the_direct_images() {
    let module = solver_module();
    let (delayed, always) = update_controls();
    let placed = with_claims(include_str!("placed.lsrm"), true);
    for (body, hash, pc, stop, handler, fetch, join, conditional, store) in [
        (
            placed.as_str(),
            "c420144f35709587e49c865d39da9286212460f17d9c299231353a47017e5d3e",
            62,
            73,
            84,
            94,
            115,
            false,
            67,
        ),
        (
            SOLVER,
            "9b2fc313353d94a33b7e2926ff6c7ea8944cb70e3dd14ecdc3a16e9b3cde0524",
            62,
            73,
            84,
            94,
            115,
            false,
            67,
        ),
        (
            include_str!("reordered.lsrm"),
            "2ce4b5373f0b419236942256964dc72f2c528db0b425e1cb5be25ae66315cf5a",
            72,
            83,
            94,
            104,
            125,
            false,
            77,
        ),
        (
            delayed.as_str(),
            "10862f03416b7ea6ed38776665445d3bcdaffb52c0f5cb672978c8b636a78ff5",
            72,
            83,
            94,
            104,
            125,
            false,
            81,
        ),
        (
            always.as_str(),
            "7430b7f14f53368523d421fb4faf1e63e10dc3bfb0807c8ecb9360df55881f61",
            72,
            90,
            101,
            111,
            132,
            false,
            88,
        ),
        (
            include_str!("conditional.lsrm"),
            "5e084f5ebdfed716a5eb56f33c71044b0727882d90f2704ecfa8ce8f67ec379e",
            72,
            90,
            101,
            111,
            132,
            true,
            88,
        ),
    ] {
        let g = Region::parse(&module, body).unwrap();
        let (source, leaf) = g.direct_caller("checked", LIMIT).unwrap();
        let actual: Vec<_> = g.report().instructions.iter().map(|i| i.word).collect();
        assert_eq!(actual, leaf.words);
        assert_eq!(image_hash(&leaf), hash);
        assert!(source.contains(&format!("\ndef image : Words := {actual:?}\n")));
        let source = source.strip_suffix(END).unwrap();
        let (_, last) = source.rsplit_once("theorem checked : ").unwrap();
        let (resources, _) = last.split_once(" := ").unwrap();
        let mut proof = source.replace("theorem checked : ", "theorem resources : ");
        proof.push_str("end Laser.RegionCredits\n");
        proof.push_str(MODEL.strip_prefix("import Std\n").unwrap());
        let update = UPDATE.strip_prefix("import BlockStep\n").unwrap();
        if body == placed {
            // The requested physical pair is fixed independently of
            // the assignments and of the observed instruction words.
            assert!(resources.contains("EventHistories image"));
            assert!(resources.contains("allocation.OnPaths image"));
            proof.push_str(&update.replace("Nat × Nat := (0,1)", "Nat × Nat := (24,25)"));
            proof.push_str(
                r#"
open Laser.RegionCredits in
example : allocation.locations.take 2 =
    [16 + Update.carryRegisters.1, 16 + Update.carryRegisters.2] := by decide +kernel
"#,
            );
        } else {
            proof.push_str(update);
        }
        let entry = pc - 4;
        let steps = if stop - pc == 18 {
            "Update.conditionalStep (by intro; exact ⟨rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩)"
        } else {
            "Update.denseStep (by intro; rfl)"
        };
        proof.push_str(&format!(
            r#"
namespace Laser.RegionCredits
set_option maxRecDepth 12000
set_option maxHeartbeats 6000000

def singleEntry (code : List Site) (lo hi : Nat) : Bool :=
  lo < hi && hi < code.length && code.zipIdx.all fun ⟨s,i⟩ =>
    s.op.edges.all fun e => !(lo < e.1 && e.1 < hi) || (lo ≤ i && i < hi)

def matchesTargets (ws : Words) (code : List Site) :=
  ws.length == code.length && code.zipIdx.all fun ⟨s,i⟩ =>
    targets ws clocks i (ws.getD i 0) s.op code

-- The last two comparisons only check the presence of expected
-- words. Pass provenance is an entry assumption, not a conclusion.
def boundaries :=
  matchesTargets image graph &&
  singleEntry graph {entry} {pc} && singleEntry graph {pc} {stop} &&
  singleEntry graph {fetch} ({fetch}+2) && singleEntry graph {join} ({join}+7) &&
  image[38]? == some 0xd280000a && image[40]? == some 0x9100054a

theorem transition : Update.Transition image {pc} {stop} {conditional} :=
  {steps}
-- Require the separate proofs even with every outside step disabled.
open BlockStep in
def confined :=
  Update.Dispatch (clipped image {entry} {pc}) {entry} {pc} {handler} ∧
  Update.Transition (clipped image {pc} {stop}) {pc} {stop} {conditional} ∧
  Update.Merge (clipped image {join} ({join}+7)) {join} {handler} {pc} ∧
  Update.Fetch (clipped image {fetch} ({fetch}+2)) {fetch}

theorem firstExits : confined :=
  ⟨(by intro; rfl), {steps}, ⟨(by intro; rfl),(by intro; rfl)⟩, (by intro; rfl)⟩

theorem checked : {resources} ∧ boundaries ∧ confined ∧
    Update.Transition image {pc} {stop} {conditional} ∧
    Update.Normal image {entry} {stop} {handler} {conditional} ∧
    Update.Handled image {join} {handler} {stop} {conditional} ∧
    Update.Fetch image {fetch} :=
  ⟨resources, by decide +kernel, firstExits, transition,
   Update.normal (by intro; rfl) transition,
   Update.handled ⟨(by intro; rfl),(by intro; rfl)⟩ transition,
   by intro; rfl⟩
"#
        ));
        proof.push_str(include_str!("Refute.lean"));
        assert_eq!(actual[store], 0xad004570);
        proof.push_str(&format!(
            r#"
example : ¬ Update.Transition (image.set {store} 0xad004171) {pc} {stop} {conditional} := by
  intro h
  exact Faults.refute 32 (Faults.returns {stop} 4 5) rfl rfl (h Faults.different)
"#
        ));
        if conditional {
            proof.push_str(include_str!("Mutations.lean"));
        }
        proof.push_str(END);
        let now = std::time::Instant::now();
        replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
        eprintln!(
            "{hash} joint proof {:?} bytes {}",
            now.elapsed(),
            proof.len()
        );
    }
}

#[test]
fn carries_on_the_second_pass_even_without_a_store() {
    let module = solver_module();
    let mut g = Region::parse(&module, include_str!("conditional.lsrm")).unwrap();
    for line in include_str!("commit.cases").lines() {
        assert_eq!(g.caller_sample("checked", line).unwrap().calls, 1);
    }
    let code = &g.report().instructions;
    // Sixteen first passes of two rows. Eight second passes read
    // the upper row through a self edge and skip both commits.
    assert_eq!(
        (code[72].visits, code[88].visits, code[111].visits),
        (48, 32, 24)
    );
}

#[test]
#[ignore = "requires Apple Arm64 tools and pinned Lean"]
fn direct_update_replay() {
    let dir = Scratch::new().unwrap();
    let file = dir.0.join("contract.lsrk");
    let data = dir.0.join("more.cases");
    let listing = dir.0.join("solver.lsrm");
    let lines = solver_cases();
    fs::write(&file, solver_source()).unwrap();
    fs::write(&data, lines).unwrap();
    let (delayed, always) = update_controls();
    let swapped = swapped_state();
    let reused = PLACED.replace("lower = v24", "lower = v22");
    for body in [
        PLACED,
        reused.as_str(),
        swapped.as_str(),
        delayed.as_str(),
        always.as_str(),
        SOLVER,
        include_str!("reordered.lsrm"),
        include_str!("conditional.lsrm"),
    ] {
        fs::write(&listing, body).unwrap();
        trial(
            file.to_str().unwrap(),
            listing.to_str().unwrap(),
            data.to_str().unwrap(),
            Some(LIMIT),
            Some("checked"),
            true,
        )
        .unwrap();
    }
}

fn solver_cases() -> String {
    let path =
        std::env::var_os("LASER_CASES").expect("set LASER_CASES to the 749-case replay file");
    let mut lines = fs::read_to_string(path).unwrap();
    assert_eq!(lines.lines().count(), 749);
    assert!(lines.ends_with('\n'));
    assert!(lines.lines().all(|s| s.contains("=>") && !s.contains("//")));
    lines.push_str(include_str!("commit.cases"));
    assert_eq!(
        blake3_hex(lines.as_bytes()),
        "d2e9c4def52a8d6dcb6e0e214b65ae322f6b9fd163dda3072214b42222bdefc8"
    );
    lines
}

// @ref LLP 0047.010.004#revision — a local exit must supply both
// results even on a branch the sampled workload happens to miss.
#[test]
fn private_call_solver_results() {
    let module = solver_module();
    let text = include_str!("outlined.lsrm");
    let g = Region::parse(&module, text).unwrap();
    let (_, leaf) = g.direct_caller("checked", LIMIT).unwrap();
    assert_eq!(
        image_hash(&leaf),
        "44fd052c72a19427be2b5353a400d30b8198e893d305f4fbff3e6712ff0cab7b"
    );
    let bad = text
        .replace("    orr v.rowHigh", "    cbz x12, skip\n    orr v.rowHigh")
        .replace("  end\n  returns", "  skip:\n  end\n  returns");
    let e = Region::parse(&module, &bad).err().unwrap();
    assert!(e.contains("missing fresh result"), "{e}");
}

#[test]
#[ignore = "requires Darwin Arm64, pinned Lean and LASER_CASES"]
fn private_call_solver_replay() {
    let dir = Scratch::new().unwrap();
    let file = dir.0.join("contract.lsrk");
    let data = dir.0.join("more.cases");
    let listing = dir.0.join("outlined.lsrm");
    fs::write(&file, solver_source()).unwrap();
    fs::write(&data, solver_cases()).unwrap();
    for body in [
        include_str!("outlined.lsrm"),
        include_str!("shared_handler.lsrm"),
    ] {
        fs::write(&listing, body).unwrap();
        trial(
            file.to_str().unwrap(),
            listing.to_str().unwrap(),
            data.to_str().unwrap(),
            Some(LIMIT),
            Some("checked"),
            true,
        )
        .unwrap();
    }
}

#[test]
#[ignore = "optional counting across a checked caller replay file"]
fn count_store_decisions() {
    let module = solver_module();
    let mut g = Region::parse(&module, include_str!("conditional.lsrm")).unwrap();
    let lines = fs::read_to_string(std::env::var_os("LASER_CASES").unwrap()).unwrap();
    for line in lines.lines() {
        g.caller_sample("checked", line).unwrap();
    }
    let code = &g.report().instructions;
    eprintln!(
        "{} cases, {} updates, {} stores to after, {} handler reads",
        lines.lines().count(),
        code[72].visits,
        code[88].visits,
        code[111].visits
    );
}
