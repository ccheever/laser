import STune.Split.Control.SourceForms
import SClean.Split.Control.MemoryInput
import SClean.Split.Control.LoadReads

/-!
[inferred] Recover old address equalities from its successful symbolic row,
before using the independently admitted reference family for read provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual old operands justify the source footprint.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] SClean.Position.source SClean.Position.target
  SClean.Position.kept SClean.Position.point SClean.Demand.proposal

theorem old_memory_source (cursor : Old.Cursor) (load : Bool) (size : Arm64.Size)
    (rt rn : Reg) (mode : Address)
    (chosen : SClean.Split.Control.selected cursor.index = some (.memory load size rt rn mode)) :
    SClean.Position.source cursor.index = .memory load size rt rn mode := by
  have checked := old_memory_form cursor.index cursor.bounds.2.2
  unfold oldMemoryForm at checked
  rw [chosen] at checked
  exact of_decide_eq_true checked

theorem old_indirect_check (cursor : Old.Cursor) (load : Bool) (size : Arm64.Size)
    (rt rn : Fin 31) (offset : Addr) (scalar : size ≠ .q) (nonframe : rn.val ≠ 6)
    (actual : SClean.Position.source cursor.index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (chosen : SClean.Split.Control.selected cursor.index = some (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))) :
    (if load then
      SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
        ((SClean.Tables.interpret cursor.before).target rn.val) = true ∨
      (size = .b ∧ offset = 0 ∧ SClean.Symbolic.poolAddress
        ((SClean.Tables.interpret cursor.before).source rn.val)
        ((SClean.Tables.interpret cursor.before).target rn.val) = true)
    else
      SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
        ((SClean.Tables.interpret cursor.before).target rn.val) = true ∧
      SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rt.val)
        ((SClean.Tables.interpret cursor.before).target rt.val) = true) := by
  obtain ⟨after,checked,_⟩ := cursor.step
  obtain ⟨result,checked,_⟩ := cursor.symbolic_step after checked
  rw [actual,chosen] at checked
  dsimp only [SClean.Symbolic.step] at checked
  rw [if_neg (SClean.Split.Control.reg_nonframe rn nonframe)] at checked
  simp only [Recipe.reg_toNat,rt.isLt,rn.isLt,true_and,↓reduceIte] at checked
  rw [if_pos scalar] at checked
  cases load with
  | true =>
    rw [if_pos rfl] at checked
    split at checked
    · rename_i accepted
      rcases Bool.or_eq_true_iff.mp accepted with common | pool
      · exact Or.inl common
      · simp only [Bool.and_eq_true,Bool.true_and] at pool
        exact Or.inr ⟨of_decide_eq_true pool.1.1,of_decide_eq_true pool.1.2,pool.2⟩
    · contradiction
  | false =>
    rw [if_neg (by decide : ¬false = true)] at checked
    split at checked
    · rename_i accepted
      simp only [Bool.and_eq_true] at accepted
      exact ⟨accepted.1.1,accepted.1.2⟩
    · contradiction

theorem old_common_address (old : SClean.Split.Run) (cursor : Old.Cursor)
    (sources : Old.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : Old.RowInvariant old cursor sources source)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (actual : SClean.Position.source cursor.index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (chosen : SClean.Split.Control.selected cursor.index = some (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (same : SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) :
    ∀ placement, (sources placement).machine.x rn = source.machine.x rn := by
  have sourceValid := cursor.source_valid
  rw [actual] at sourceValid
  have targetDemand := cursor.target_checked
  rw [chosen] at targetDemand
  obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have sourceMember : rn.val ∈ cursor.row.live := by
    cases load with
    | false => exact (SClean.UnknownDemand.store cursor.row size rt rn offset nonframe ordinary sourceValid.checked).1
    | true => exact (SClean.UnknownDemand.load cursor.row size rt rn offset nonframe ordinary sourceValid.checked).1
  have targetMember : rn.val ∈ cursor.targetRow.live := by
    cases load with
    | false => exact (SClean.UnknownDemand.store (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
        size rt rn offset nonframe ordinary targetEffects).1
    | true => exact (SClean.UnknownDemand.load (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
        size rt rn offset nonframe ordinary targetEffects).1
  intro placement
  obtain ⟨environment,related,_⟩ := invariant.meaning placement
  exact SClean.JointValues.register cursor.row.live cursor.targetRow.live
    (SClean.Tables.interpret cursor.before) environment old.a.frames
    (sources placement).machine source.machine related rn sourceMember targetMember same

#print axioms old_indirect_check
end STune.Split.Control
