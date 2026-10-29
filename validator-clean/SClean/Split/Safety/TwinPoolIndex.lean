import SClean.Split.Safety.TwinSpecialFrame
import SClean.Split.Safety.PoolAddress

/-!
[inferred] The actual guarded prefix supplies the index entering the pool
addition. Both source placements therefore form their own pool plus x9.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the semantic index through the relocated address construction.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem pool_index_code : guardAddress 4995 = poolAddressPrefix ++ [Recipe.mul 0 0 1,.adr false (Recipe.reg 1) 15964] := by decide +kernel

theorem pool_index_keeps : (guardAddress 4995).all (RegisterPath.keeps 9) = true := by decide +kernel

attribute [local irreducible] guardAddress

theorem pool_index_execution (initial : Arm64.State) :
    (Lower.execList (guardAddress 4995) initial).x 0 = initial.x 9 := by
  rw [pool_index_code,Lower.execList_append]
  let middle := Lower.execList poolAddressPrefix initial
  have lhs : middle.x 0 = initial.x 9 := by
    change (Lower.execList (Recipe.compactConstant 1 1) (Arm64.exec (Recipe.move 0 9) initial)).x 0 = _
    rw [Recipe.compactConstant_other _ 1 0 1 (by decide),Recipe.move_correct,Recipe.write_reg_same]
  have rhs : middle.x 1 = 1 := Recipe.compactConstant_value (Arm64.exec (Recipe.move 0 9) initial) 1 1
  change (Arm64.exec (.adr false (Recipe.reg 1) 15964) (Arm64.exec (Recipe.mul 0 0 1) middle)).x 0 = initial.x 9
  change ((Arm64.exec (Recipe.mul 0 0 1) middle).writeX (Recipe.reg 1)
    ((Arm64.exec (Recipe.mul 0 0 1) middle).pc+15964)).x 0 = initial.x 9
  rw [Recipe.write_reg_other _ 1 0 _ (by decide),Recipe.mul_correct,Recipe.write_reg_same,lhs,rhs]
  bv_decide

theorem guarded_pool_index (source : Arm64.State) (history : GuardHistory 4995 source) : source.x 0 = source.x 9 := by
  obtain ⟨before,_,equal⟩ := history.2 ⟨by decide,by decide⟩
  rw [equal]
  exact (pool_index_execution (guardResult before)).trans
    (RegisterPath.lower (guardAddress 4995) 9 (guardResult before) pool_index_keeps).symm

theorem twin_pool_add (run : Run) (source other : FragmentV1Machine.State)
    (related : TwinRelated run 4995 source other) (indexValue : source.machine.x 0 = source.machine.x 9) :
    TwinRelated run 4996 (Word.exec (Position.source 4995) source) (Word.exec (Position.source 4995) other) := by
  have actual : Position.source 4995 = Recipe.add 0 1 0 := by decide +kernel
  have commonIndex := related.registers 0 (by decide)
  have commonNine := related.registers 9 (by decide)
  have otherIndex : other.machine.x 0 = other.machine.x 9 := commonIndex.symm.trans (indexValue.trans commonNine)
  have bases := related.poolBase rfl
  rw [actual]
  apply twin_special_assemble run 4995 4996 source other related (by decide) _ actual (by decide) (by decide)
  · intro register member
    have constraints := (twin_live_register 4996 register).mp member
    have different : register ≠ 0 := by
      intro equal
      subst register
      exact constraints.2.2.elim (by decide) (by decide)
    rw [Recipe.add_correct,Recipe.add_correct,Recipe.write_reg_other _ 0 register _ different,
      Recipe.write_reg_other _ 0 register _ different]
    apply related.registers register
    exact (twin_live_register 4995 register).mpr ⟨constraints.1,constraints.2.1,Or.inr (by decide)⟩
  · rw [Recipe.add_correct]
    rfl
  · rw [Recipe.add_correct]
    rfl
  · intro impossible
    omega
  · intro _
    rw [Recipe.add_correct,Recipe.add_correct,Recipe.write_reg_same,Recipe.write_reg_same,
      Recipe.write_reg_other _ 0 9 _ (by decide),Recipe.write_reg_other _ 0 9 _ (by decide),
      bases.1,bases.2,indexValue,otherIndex]
    exact ⟨rfl,rfl⟩

end SClean.Split.Safety
