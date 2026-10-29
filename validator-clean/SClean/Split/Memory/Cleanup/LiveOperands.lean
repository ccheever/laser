import SClean.Split.Memory.Cleanup.Semantic

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] A retained unknown store has genuinely equal address and payload
registers, because its checked expressions are interpreted on both machines.
-- @ref LLP 0002.003#34-producers — justify common writes using actual live operands.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem store_operands (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values result : Symbolic.Pair) (index : Nat) (leftPool rightPool frame : Addr)
    (source target : Arm64.State) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (meaning : Meaning frame leftPool rightPool sourceRow.live targetRow.live values source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (next : Option Instr) (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow next = true)
    (checked : Symbolic.step index sourceRow.out (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) next values = some result) :
    next = some (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) ∧
      source.x rn = target.x rn ∧ source.x rt = target.x rt := by
  have notBase : Recipe.reg rn ≠ (6 : Reg) := by
    intro same
    exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat same)
  simp only [Symbolic.step,Recipe.reg_toNat] at checked
  rw [if_neg notBase,if_pos ⟨rt.isLt,rn.isLt,scalar⟩] at checked
  cases next with
  | none => simp only [Bool.false_eq_true,↓reduceIte] at checked; contradiction
  | some next =>
    dsimp only at checked
    split at checked
    · rename_i same
      subst next
      simp only [Bool.false_eq_true,↓reduceIte] at checked
      split at checked
      · rename_i equal
        simp only [Bool.and_eq_true] at equal
        obtain ⟨environment,_bases,related⟩ := meaning
        have sourceUses := UnknownDemand.store sourceRow size rt rn offset nonframe ordinary sourceEffects
        obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
        have targetUses := UnknownDemand.store (TargetEffects.row sourceRow targetRow effect) size rt rn offset nonframe ordinary targetEffects
        exact ⟨rfl,JointValues.register _ _ _ _ _ _ _ related rn sourceUses.1 targetUses.1 equal.1.1,
          JointValues.register _ _ _ _ _ _ _ related rt sourceUses.2.1 targetUses.2.1 equal.1.2⟩
      · contradiction
    · contradiction

#print axioms store_operands
end SClean.Split.Memory.Cleanup
