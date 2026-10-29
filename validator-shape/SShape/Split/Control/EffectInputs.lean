import SShape.Split.Control.OrdinaryFacts

-- @ref LLP 0002.003#34-producers — interpret checked actual operands for non-call instructions.
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem ordinary_noncall_effects (index : Nat) (ordinary : ordinary index = true)
    (summary : SPromote.Static.Effects) (effect : SPromote.Static.effects (Certificate.source index) = some summary)
    (noCall : ∀ off, Certificate.source index ≠ .branch true off) :
    actualEffects index = (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) := by
  rw [ordinary_effects index ordinary]
  generalize actual : Certificate.source index = instruction at effect noCall ⊢
  cases instruction with
  | branch link off =>
    cases link with
    | false => simp [STune.Checker.effects,effect]
    | true => exact False.elim (noCall off rfl)
  | _ => simp [STune.Checker.effects,effect]

 theorem effect_inputs (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (normal : Normal run index source target) (ordinary : ordinary index = true)
    (summary : SPromote.Static.Effects) (effect : SPromote.Static.effects (Certificate.source index) = some summary)
    (noCall : ∀ off, Certificate.source index ≠ .branch true off)
    (keys : ∀ q ∈ summary.uses, q < 30 ∨ q = 32) : Agree summary.uses source.machine target.machine := by
  have effects := ordinary_noncall_effects index ordinary summary effect noCall
  apply agree_weaken (live index) summary.uses source.machine target.machine normal.data
  intro q member
  have key := keys q member
  apply checked_inputs index normal.bound q ?_ key
  rw [effects]
  exact List.mem_filter.mpr ⟨member,by simp only [decide_eq_true_eq]; omega⟩

end SShape.Split.Control
