import SShape.Split.Control.Invariant

/-! [inferred] Extract exact live inputs, carried data and successor bounds
from the independently kernel-checked finite proposal.
-- @ref LLP 0002.003#34-producers — use checked interprocedural demand facts at actual states.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal liveData STune.bundle bundle

 theorem live_key (index : Nat) (bound : index < 4419) (q : Nat) (member : q ∈ live index) : q < 30 ∨ q = 32 := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.1.1.1.1 q member)

 theorem checked_inputs (index : Nat) (bound : index < 4419) (q : Nat)
    (used : q ∈ (actualEffects index).1) (key : q < 30 ∨ q = 32) : q ∈ live index := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have member : q ∈ (actualEffects index).1.filter dataKey := List.mem_filter.mpr ⟨used,by simpa [dataKey] using key⟩
  exact List.contains_iff_mem.mp (List.all_eq_true.mp checked.1.1.1.1.2 q member)

 theorem checked_carried (index : Nat) (bound : index < 4419) (next : Nat)
    (successor : next ∈ realNext liveData.calls index) (q : Nat) (member : q ∈ live next)
    (unwritten : q ∉ (actualEffects index).2) : q ∈ live index := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have one := List.all_eq_true.mp checked.1.1.1.2 next successor
  have carry := (Bool.and_eq_true_iff.mp one).2
  have filtered : q ∈ (live next).filter (fun q => q ∉ (actualEffects index).2) := List.mem_filter.mpr ⟨member,by simpa using unwritten⟩
  exact List.contains_iff_mem.mp (List.all_eq_true.mp carry q filtered)

 theorem successor_bound (index : Nat) (bound : index < 4419) (next : Nat)
    (member : next ∈ realNext liveData.calls index) : next < 4419 := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have one := List.all_eq_true.mp checked.1.1.1.2 next member
  exact of_decide_eq_true (Bool.and_eq_true_iff.mp one).1

 theorem successor_boundary (index : Nat) (bound : index < 4419) (atBoundary : boundary index = true) (next : Nat)
    (member : next ∈ realNext liveData.calls index) : boundary next = true := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have all := checked.1.2
  rw [atBoundary] at all
  exact List.all_eq_true.mp all next member

 theorem ordinary_form (index : Nat) (bound : index < 4419) (normal : ordinary index = true) : instructionForm index = true := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have all := checked.1.1.2
  rw [normal] at all
  exact (Bool.and_eq_true_iff.mp all).1

 theorem call_member (index : Nat) (bound : index < 4419) (off : Addr)
    (actual : Certificate.source index = .branch true off) : index ∈ liveData.calls := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have found := checked.2
  rw [actual] at found
  exact List.contains_iff_mem.mp found

end SShape.Split.Control
