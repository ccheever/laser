import SShape.Split.Memory.FiniteFacts

-- @ref LLP 0002.003#34-producers — interpret the checked boundary demand as membership and carry facts.
namespace SShape.Split.Memory.Demand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
attribute [local irreducible] proposal

theorem fields (i : Nat) (bound : i < 4419) :
    expectedEffects i = some ((row i).uses,(row i).defs) ∧ (row i).next = next i := by
  have all := checked i bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at all
  exact ⟨all.1.1.1.1.2.1,all.1.1.1.1.2.2⟩

theorem live_data (i : Nat) (bound : i < 4419) (q : Nat) (member : q ∈ (row i).live) :
    (q < 31 ∧ q ≠ 30) ∨ q = 32 := by
  have all := checked i bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at all
  exact of_decide_eq_true (List.all_eq_true.mp all.1.1.1.2 q member)

theorem uses_live (i : Nat) (bound : i < 4419) (q : Nat) (member : q ∈ (row i).uses) : q ∈ (row i).live := by
  have all := checked i bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at all
  simpa only [List.contains_iff_mem] using List.all_eq_true.mp all.1.1.2 q member

theorem successor (i : Nat) (bound : i < 4419) (j : Nat) (member : j ∈ (row i).next) : j < 4419 := by
  have all := checked i bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at all
  have one := List.all_eq_true.mp all.1.2 j member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at one
  exact one.1

theorem carry (i : Nat) (bound : i < 4419) (j : Nat) (member : j ∈ (row i).next)
    (q : Nat) (live : q ∈ (row j).live) (unwritten : q ∉ (row i).defs) : q ∈ (row i).live := by
  have all := checked i bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at all
  have one := List.all_eq_true.mp all.1.2 j member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at one
  simpa only [List.contains_iff_mem] using List.all_eq_true.mp one.2 q (by simpa using And.intro live unwritten)

theorem ordinary (i : Nat) (bound : i < 4419) (outside : interior i = false) (normal : special i = false) :
    sourceForm (Certificate.source i) = true ∧ (Certificate.row i).width = true ∧
    Certificate.emitted i = [Checker.relocated i] := by
  have all := checked i bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at all
  have final := all.2
  rw [outside,normal] at final
  simp only [Bool.or_false,Bool.false_eq_true,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at final
  exact ⟨final.1.1,final.2⟩

theorem ordinary_effects (i : Nat) (bound : i < 4419) (outside : interior i = false) (normal : special i = false) :
    effects (Certificate.source i) = some ((row i).uses,(row i).defs) := by
  have all := (fields i bound).1
  have exceptions : i ≠ 76 ∧ i ≠ 1844 ∧ i ≠ 3362 ∧ i ≠ 3390 ∧ i ≠ 3934 := by
    simpa only [special,decide_eq_false_iff_not,List.mem_cons,List.not_mem_nil,or_false,not_or] using normal
  simpa [expectedEffects,outside,exceptions.1,
    exceptions.2.1,exceptions.2.2.1,exceptions.2.2.2.1,exceptions.2.2.2.2,
    ] using all

end SShape.Split.Memory.Demand
