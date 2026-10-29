import SShape.Split.Control.OrdinaryFacts

/-! [inferred] Ordinary edges never enter the two interior newline emission
boundaries. Actual calls and all saved continuations retain physical coordinates.
-- @ref LLP 0002.003#34-producers — connect the dynamic macro-boundary map to relocated ordinary control and saved links.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem continuations_checked : (liveData.calls.map (·+1)).all (fun index => decide (coordinate index = point index)) = true := by
  decide +kernel

 theorem callees_checked : liveData.calls.all (fun index => match Certificate.source index with
    | .branch true off => let destination := (BitVec.ofNat 64 (4*index)+off).toNat/4
      decide (coordinate destination = point destination)
    | _ => true) = true := by decide +kernel

 theorem continuation_coordinate (call : Nat) (member : call ∈ liveData.calls) : coordinate (call+1) = point (call+1) :=
  of_decide_eq_true (List.all_eq_true.mp continuations_checked (call+1) (List.mem_map.mpr ⟨call,member,rfl⟩))

 theorem callee_coordinate (call : Nat) (member : call ∈ liveData.calls) (off : Addr)
    (actual : Certificate.source call = .branch true off) :
    coordinate ((BitVec.ofNat 64 (4*call)+off).toNat/4) = point ((BitVec.ofNat 64 (4*call)+off).toNat/4) := by
  have checked := List.all_eq_true.mp callees_checked call member
  rw [actual] at checked
  exact of_decide_eq_true checked

 theorem entered_coordinate (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true) (next : Nat)
    (member : next ∈ Checker.next index (Certificate.source index)) : coordinate next = point next := by
  have checked := Sound.checked index bound
  unfold Checker.check at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  have metadata := checked.1.1.1.1
  have oldMember : next ∈ (row index).successors := by rw [metadata.2.2.2.2.2.2]; exact member
  have edge := List.all_eq_true.mp checked.1.1.2 next oldMember
  have enters := (Bool.and_eq_true_iff.mp edge).2
  simp only [Checker.enters,Bool.and_eq_true] at enters
  have outside := (ordinary_parts index ordinary).1
  have absent : ¬ (76 < next ∧ next < 91) := by
    simpa only [outside,decide_false,Bool.or_false,Bool.not_eq_true',decide_eq_false_iff_not] using enters.2
  have ne80 : next ≠ 80 := by omega
  have ne88 : next ≠ 88 := by omega
  simp only [coordinate,ne80,ne88,↓reduceIte]

 theorem ordinary_successor_coordinate (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true)
    (next : Nat) (member : next ∈ realNext liveData.calls index) : coordinate next = point next := by
  have edges := ordinary_next index ordinary
  generalize actual : Certificate.source index = instruction at edges
  cases instruction with
  | branch link off =>
    cases link with
    | false =>
      apply entered_coordinate index bound ordinary next
      rw [actual]
      rw [edges] at member
      exact member
    | true =>
      rw [edges] at member
      have equal := List.mem_singleton.mp member
      subst next
      exact callee_coordinate index (call_member index bound off actual) off actual
  | branchReg rn ret =>
    rw [edges] at member
    obtain ⟨call,called,rfl⟩ := List.mem_map.mp member
    exact continuation_coordinate call called
  | _ =>
    apply entered_coordinate index bound ordinary next
    rw [actual]
    rw [edges] at member
    exact member

end SShape.Split.Control
