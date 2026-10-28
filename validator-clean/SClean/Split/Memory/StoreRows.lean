import SClean.Split.Memory.Operands
import SClean.TargetEffects

/-!
[inferred] An accepted ordinary-store row demands and equates its real address
and payload operands. This connects the memory induction to live symbolic
interpretation, rather than assuming a byte-equality conclusion at the store.
-- @ref LLP 0002.003#34-producers — consume the checked store row through actual register meanings.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem store_step_equalities (index : Nat) (after : List Nat) (values next : Symbolic.Pair)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6)
    (checked : Symbolic.step index after
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))
      (some (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))) values = some next) :
    Symbolic.same (values.source base.val) (values.target base.val) = true ∧
      Symbolic.same (values.source input.val) (values.target input.val) = true := by
  have baseNe : Recipe.reg base ≠ (6 : Arm64.Reg) := by
    intro same
    have numeric := congrArg BitVec.toNat same
    rw [Recipe.reg_toNat] at numeric
    exact nonframe numeric
  simp only [Symbolic.step,baseNe,↓reduceIte,Recipe.reg_toNat,
    input.isLt,base.isLt,true_and] at checked
  simp only [scalar,↓reduceIte] at checked
  simp only [Bool.false_eq_true,↓reduceIte] at checked
  split at checked
  · rename_i accepted
    simp only [Bool.and_eq_true] at accepted
    exact accepted.1
  · contradiction

theorem store_registers (index : Nat) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (values next : Symbolic.Pair) (environment : Interpretation.Environment)
    (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6) (nonlink : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow
      (some (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))) = true)
    (checked : Symbolic.step index sourceRow.out
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))
      (some (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))) values = some next) :
    source.x base = target.x base ∧ source.x input = target.x input := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
  have names := store_step_equalities index sourceRow.out values next size input base offset scalar nonframe checked
  have left := UnknownDemand.store sourceRow size input base offset nonframe nonlink sourceEffects
  have right := UnknownDemand.store (TargetEffects.row sourceRow targetRow effect)
    size input base offset nonframe nonlink targetEffects
  exact ⟨JointValues.register _ _ values environment frame source target related base left.1 right.1 names.1,
    JointValues.register _ _ values environment frame source target related input left.2.1 right.2.1 names.2⟩

#print axioms store_registers
end SClean.Split.Memory
