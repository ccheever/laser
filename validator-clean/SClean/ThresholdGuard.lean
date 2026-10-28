import SClean.Position
import Validator.Lower.FragmentV1.ScalarExtras

/-!
[observed] The source pool load is guarded by source words 4986--4990.
[inferred] Interpret the comparison and materialized Boolean using existing
generic ISA recipes. This local theorem does not assert that the global
cleanup invariant already carries the bound into the pool-load block.
-- @ref LLP 0002.003#34-producers — derive the actual pool guard rather than trusting a producer's range annotation.
-/
namespace SClean.ThresholdGuard
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def code (input : Fin 31) (limit : Addr) : List Arm64.Instr :=
  [Recipe.move 0 input] ++ Recipe.compactConstant 1 limit ++
    [Recipe.comparison 0 1,Recipe.conditionCode 0 3]

theorem value (source : Arm64.State) (input : Fin 31) (limit : Addr) :
    (Lower.execList (code input limit) source).x 0 =
      if decide ((source.x input).toNat < limit.toNat) then 1 else 0 := by
  let middle := Lower.execList (Recipe.compactConstant 1 limit) (Arm64.exec (Recipe.move 0 input) source)
  have lhs : middle.x 0 = source.x input := by
    simp [middle,Recipe.compactConstant_other,Recipe.move_correct,Recipe.write_reg_same]
  have rhs : middle.x 1 = limit := Recipe.compactConstant_value _ 1 limit
  have result := Recipe.conditionCode_correct (Arm64.exec (Recipe.comparison 0 1) middle) 0 3
  simp only [Recipe.comparison_correct] at result
  change (Arm64.exec (Recipe.conditionCode 0 3)
    {middle with flags := (Arm64.addWithCarry (middle.x 0) (~~~middle.x 1) true).2,pc := middle.pc+4}).x 0 =
    (if Arm64.condition (Arm64.addWithCarry (middle.x 0) (~~~middle.x 1) true).2 3 then 1 else 0) at result
  have condition := Recipe.comparison_condition .lt .unsigned (middle.x 0) (middle.x 1) (by simp)
  simp only [Recipe.signedness_beq] at condition
  change Arm64.condition (Arm64.addWithCarry (middle.x 0) (~~~middle.x 1) true).2 3 =
    decide ((middle.x 0).toNat < (middle.x 1).toNat) at condition
  rw [condition,lhs,rhs] at result
  have expanded : Lower.execList (code input limit) source =
      Arm64.exec (Recipe.conditionCode 0 3) (Arm64.exec (Recipe.comparison 0 1) middle) := by
    rw [code,Lower.execList_append,Lower.execList_append]
    rfl
  rw [expanded,Recipe.comparison_correct,lhs,rhs]
  exact result

theorem bound (source : Arm64.State) (input : Fin 31) (limit : Addr)
    (nonzero : (Lower.execList (code input limit) source).x 0 ≠ 0) :
    (source.x input).toNat < limit.toNat := by
  rw [value] at nonzero
  by_cases inside : (source.x input).toNat < limit.toNat
  · exact inside
  · simp [inside] at nonzero

theorem compare_fallthrough (source : Arm64.State) (register : Arm64.Reg) (offset : Addr)
    (different : offset ≠ 4)
    (fallthrough : (Arm64.exec (.compareBranch .x64 false register offset) source).pc = source.pc+4) :
    source.read .x64 register ≠ 0 := by
  intro zero
  simp only [Arm64.exec,zero,bne_self_eq_false,beq_self_eq_true,↓reduceIte] at fallthrough
  apply different
  bv_omega

set_option maxHeartbeats 0 in
theorem source_prefix :
    [Position.source 4986,Position.source 4987,Position.source 4988,Position.source 4989] = code 9 309 := by
  decide +kernel

set_option maxHeartbeats 0 in
theorem source_branch : Position.source 4990 = .compareBranch .x64 false 0 36 := by decide +kernel

#print axioms value
#print axioms bound
#print axioms compare_fallthrough
#print axioms source_prefix
#print axioms source_branch
end SClean.ThresholdGuard
