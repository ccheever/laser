import SPromote.Checked
import SPromote.ContextPure
import SPromote.ScalarMachine

/-!
[inferred] The fixed coloring uses ordinary scalar registers only. These
bounds apply to every checked location, including values whose homes belong to
suspended frames. They exclude LR, reserved registers and SP from promotion.
-- @ref LLP 0002.003#118-s4-the-route — derive register legality from the checked allocation proposal.
-/
namespace SPromote.Names
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def colors : List Nat := [3,4,5,7,8,9,10,11,12,13,14,15,19,20,21,22,23,24,25,26,27,28]

theorem color_legal (slot : Nat) (bound : slot < 3238) :
    Static.color (8*slot) = 0 ∨ Static.color (8*slot) ∈ colors := by
  have checked := List.all_eq_true.mp RewriteFacts.colors_checked slot (List.mem_range.mpr bound)
  simpa only [TargetCheck.colorsAllowed,Bool.or_eq_true,beq_iff_eq,List.contains_iff_mem,colors] using checked

theorem color_bounds (color : Nat) (member : color ∈ colors) :
    color < 31 ∧ color ≠ 6 ∧ color ≠ 18 ∧ color ≠ 29 ∧ color ≠ 30 := by
  simp only [colors,List.mem_cons,List.not_mem_nil,or_false] at member
  omega

theorem static_cases (location : Nat) (valid : WordView.valid 3238 location = true) :
    Static.plan location = location ∨ Static.plan location ∈ colors := by
  unfold Static.plan
  split
  · exact Or.inl rfl
  · rename_i physical
    dsimp only
    split
    · rename_i assigned
      have aligned : (location-100000)%8 = 0 := by
        simp only [Bool.and_eq_true,decide_eq_true_eq] at assigned
        exact assigned.1
      have slotBound : (location-100000)/8 < 3238 := by
        simp only [WordView.valid,Bool.or_eq_true,decide_eq_true_eq,beq_iff_eq,Bool.and_eq_true] at valid
        omega
      have same : 8*((location-100000)/8) = location-100000 := by omega
      rcases color_legal ((location-100000)/8) slotBound with zero | member
      · rw [same] at zero
        simp only [Bool.and_eq_true,decide_eq_true_eq] at assigned
        exact False.elim (assigned.2 zero)
      · exact Or.inr (same ▸ member)
    · exact Or.inl rfl

theorem context_cases (context location : Nat) (valid : WordView.valid 3238 location = true) :
    Context.plan context location = location ∨ Context.plan context location ∈ colors := by
  unfold Context.plan
  split
  · exact Or.inl rfl
  · dsimp only
    split
    · exact static_cases location valid
    · exact Or.inl rfl

theorem valid_name (location : Nat) (valid : Context.validName location = true) :
    WordView.valid 3238 location = true ∧ location ≠ 30 := by
  simp only [Context.validName,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at valid
  constructor
  · simp only [WordView.valid,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq]
    omega
  · omega

theorem no_link (context location : Nat) (valid : Context.validName location = true) :
    Context.plan context location ≠ 30 := by
  rcases context_cases context location (valid_name location valid).1 with identity | member
  · rw [identity]
    exact (valid_name location valid).2
  · exact (color_bounds _ member).2.2.2.2

theorem promoted_color (context : Nat) (slot : Fin 3238) (register : Fin 31)
    (assigned : Context.plan context (ScalarMachine.slotName slot) = register.val) : register.val ∈ colors := by
  have sourceValid : WordView.valid 3238 (ScalarMachine.slotName slot) = true := by
    simp [WordView.valid,ScalarMachine.slotName,slot.isLt]
  rcases context_cases context (ScalarMachine.slotName slot) sourceValid with identity | member
  · rw [identity] at assigned
    have bound := register.isLt
    simp only [ScalarMachine.slotName] at assigned
    omega
  · simpa only [assigned] using member

theorem context_static (context location : Nat) (moved : Context.plan context location ≠ location) :
    Context.plan context location = Static.plan location := by
  by_cases physical : location < 100000
  · exact False.elim (moved (ContextPure.plan_physical context location physical))
  · have expression : Context.plan context location =
        (if (Context.frame context).base ≤ location-100000 &&
          location-100000 < (Context.frame context).base+(Context.frame context).bytes
        then Static.plan location else location) := by
      unfold Context.plan
      rw [if_neg physical]
    rw [expression] at moved ⊢
    split at moved
    · rename_i present
      rw [if_pos present]
    · exact False.elim (moved rfl)

#print axioms context_cases
#print axioms no_link
end SPromote.Names
