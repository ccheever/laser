import SShape.Split.Control.OrdinaryFacts
import Validator.Lower.FragmentV1.Fallthrough

/-! [inferred] Typed scalar effects expose exactly the live operands and
preserved LR required by the ordinary simulation.
-- @ref LLP 0002.003#34-producers — derive scalar adapters from the checked actual instruction forms.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem supported_effects (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true) :
    ∃ summary, SPromote.Static.effects instruction = some summary := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;>
    first | contradiction | exact ⟨_,rfl⟩

 theorem scalar_parts (index : Nat) (bound : index < 4419) (normal : ordinary index = true)
    (eligible : SPromote.PureSound.supported (Certificate.source index) = true) :
    ∃ summary, SPromote.Static.effects (Certificate.source index) = some summary ∧
      (∀ q ∈ summary.uses, q < 30 ∨ q = 32) ∧ 30 ∉ summary.definitions := by
  obtain ⟨summary,effect⟩ := supported_effects (Certificate.source index) eligible
  have form := ordinary_form index bound normal
  unfold instructionForm at form
  have checks : summary.uses.all dataKey = true ∧ summary.definitions.contains 30 = false := by
    generalize actual : Certificate.source index = instruction at form eligible effect
    cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> first | contradiction | skip
    all_goals simpa only [SPromote.PureSound.supported,effect,Bool.true_and,Bool.and_eq_true,Bool.not_eq_true'] using form
  refine ⟨summary,effect,?_,?_⟩
  · intro q member
    exact of_decide_eq_true (List.all_eq_true.mp checks.1 q member)
  · simpa only [List.contains_eq_mem,decide_eq_false_iff_not] using checks.2

 theorem scalar_actual_effects (index : Nat) (normal : ordinary index = true)
    (eligible : SPromote.PureSound.supported (Certificate.source index) = true) (summary : SPromote.Static.Effects)
    (effect : SPromote.Static.effects (Certificate.source index) = some summary) :
    actualEffects index = (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) := by
  rw [ordinary_effects index normal]
  generalize actual : Certificate.source index = instruction at eligible effect ⊢
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> first | contradiction | skip
  all_goals simp [STune.Checker.effects,effect]

 theorem scalar_relocated (index : Nat) (eligible : SPromote.PureSound.supported (Certificate.source index) = true) :
    Checker.relocated index = Certificate.source index := by
  unfold Checker.relocated
  generalize actual : Certificate.source index = instruction at eligible ⊢
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> first | contradiction | rfl

 theorem scalar_successor (index : Nat) (bound : index < 4419) (normal : ordinary index = true)
    (eligible : SPromote.PureSound.supported (Certificate.source index) = true) :
    index+1 < 4419 ∧ index+1 ∈ realNext liveData.calls index := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have form := checked.1.1.2
  rw [normal] at form
  have following := (Bool.and_eq_true_iff.mp form).2
  have next := ordinary_next index normal
  generalize actual : Certificate.source index = instruction at eligible following next
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> first | contradiction | skip
  all_goals
    have after : index+1 < 4419 := of_decide_eq_true following
    refine ⟨after,?_⟩
    rw [next]
    simp [Checker.next,after]

end SShape.Split.Control
