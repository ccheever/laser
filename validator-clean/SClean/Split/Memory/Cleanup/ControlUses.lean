import SClean.Split.Memory.Cleanup.Semantic
import SClean.ControlSelection

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Control operands are live independently of whether any scalar
result is demanded. LR is excluded from scalar comparison operands by the
checked image metadata.
-- @ref LLP 0002.003#34-producers — interpret actual branch operands through checked demand.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem condition_live (row : Demand.Row) (condition : BitVec 4) (offset : Addr)
    (checked : DemandSound.CheckedEffects row (.branchCond condition offset)) : 32 ∈ row.live := by
  have actual : Demand.effects row (.branchCond condition offset) = some ⟨[32],[]⟩ := rfl
  have equal := Option.some.inj (actual.symm.trans checked.effect)
  have uses := congrArg SPromote.Static.Effects.uses equal
  dsimp only at uses
  exact checked.uses 32 (by rw [←uses]; simp)

theorem compare_live (row : Demand.Row) (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr)
    (ordinary : register.val ≠ 30)
    (checked : DemandSound.CheckedEffects row (.compareBranch width nonzero (Recipe.reg register) offset)) : register.val ∈ row.live := by
  have actual : Demand.effects row (.compareBranch width nonzero (Recipe.reg register) offset) = some ⟨[register.val],[]⟩ := by
    unfold Demand.effects SPromote.Static.effects
    simp [Bind.bind,Option.bind,Pure.pure,SPromote.Static.normalize,SPromote.Static.ordered,SPromote.Static.insert,
      SPromote.Static.register,Recipe.reg_toNat,register.isLt,ordinary]
  have equal := Option.some.inj (actual.symm.trans checked.effect)
  have uses := congrArg SPromote.Static.Effects.uses equal
  dsimp only at uses
  exact checked.uses register.val (by rw [←uses]; simp)

theorem test_live (row : Demand.Row) (nonzero : Bool) (register : Fin 31) (bit : Nat) (offset : Addr)
    (ordinary : register.val ≠ 30)
    (checked : DemandSound.CheckedEffects row (.testBranch nonzero (Recipe.reg register) bit offset)) : register.val ∈ row.live := by
  have actual : Demand.effects row (.testBranch nonzero (Recipe.reg register) bit offset) = some ⟨[register.val],[]⟩ := by
    unfold Demand.effects SPromote.Static.effects
    simp [Bind.bind,Option.bind,Pure.pure,SPromote.Static.normalize,SPromote.Static.ordered,SPromote.Static.insert,
      SPromote.Static.register,Recipe.reg_toNat,register.isLt,ordinary]
  have equal := Option.some.inj (actual.symm.trans checked.effect)
  have uses := congrArg SPromote.Static.Effects.uses equal
  dsimp only at uses
  exact checked.uses register.val (by rw [←uses]; simp)

#print axioms condition_live
end SClean.Split.Memory.Cleanup
