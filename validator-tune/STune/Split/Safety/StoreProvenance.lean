import STune.Split.Safety.ReadProvenance

/-! [inferred] Ordinary indirect stores cannot overwrite saved return words.
This uses their actual classified source footprint and interpreted address,
independently of the target's ordinary write permission.
-- @ref LLP 0002.003#34-producers — protect mapped links through routed stores.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.source SClean.Position.target SClean.Position.kept SClean.Position.point SClean.Links.proposal

theorem old_store_shape (cursor : Cursor) (size : Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (scalar : size ≠ .q)
    (source : SClean.Position.source cursor.index = .memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (selected : Local.sourceOption cursor.index = some (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (result : SClean.Symbolic.Pair)
    (checked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some result) :
    SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true := by
  have selected' : SClean.Split.Control.selected cursor.index = some (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) := selected
  rw [source,selected'] at checked
  dsimp only [SClean.Symbolic.step] at checked
  rw [if_neg (SClean.Split.Control.reg_nonframe rn nonframe)] at checked
  simp only [Recipe.reg_toNat,rt.isLt,rn.isLt,true_and,↓reduceIte,Bool.false_eq_true] at checked
  rw [if_pos scalar] at checked
  split at checked
  · rename_i shape
    exact (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp shape).1).1
  · contradiction

theorem indirect_store_outside (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (size : Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) (scalar : size ≠ .q)
    (selected : Local.sourceOption cursor.index = some (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (result : SClean.Symbolic.Pair)
    (checked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some result) :
    SPromote.Scope.Outside old.a.frames SPromote.Context.links (source.machine.x rn+offset) size.bytes := by
  have raw := clean_memory_source cursor.index cursor.bounds.2.2 false size (Recipe.reg rt) (Recipe.reg rn) offset
    (SClean.Split.Control.reg_nonframe rn nonframe) selected
  have ordinary := SClean.Split.Control.memory_ordinary cursor false size rt rn offset nonframe raw
  have equal := old_store_shape cursor size rt rn offset nonframe scalar raw selected result checked
  have sourceValid := cursor.source_valid
  rw [raw] at sourceValid
  have targetDemand := cursor.target_checked
  change SClean.TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow (Local.sourceOption cursor.index) = true at targetDemand
  rw [selected] at targetDemand
  obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have sourceNeeds := SClean.UnknownDemand.store cursor.row size rt rn offset nonframe ordinary sourceValid.checked
  have targetNeeds := SClean.UnknownDemand.store (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
    size rt rn offset nonframe ordinary targetEffects
  let anchor : SClean.Split.Control.Placement old := ⟨old.base,old.space⟩
  obtain ⟨environment,related,_bases⟩ := invariant.meaning anchor
  have address := SClean.JointValues.register cursor.row.live cursor.targetRow.live (SClean.Tables.interpret cursor.before) environment
    old.a.frames (sources anchor).machine source.machine related rn sourceNeeds.1 targetNeeds.1 equal
  have scope := (SClean.Split.Control.memory_input old cursor sources source invariant false size rt rn offset nonframe raw).2 anchor
  have outside := SPromote.ProtectedMemory.classified old.a.frames (BitVec.ofNat 64 old.base)
    ⟨false,(sources anchor).machine.x rn+offset,size.bytes⟩ old.entry.frameNoWrap scope
  rw [address] at outside
  exact outside

theorem direct_nonlink (cursor : Cursor) (load : Bool) (rt : Reg) (offset : Addr) (ordinary : rt ≠ 30)
    (selected : Local.sourceOption cursor.index = some (.memory load .x rt 6 (.offset offset))) :
    offset.toNat ∉ SClean.Links.proposal.links := by
  obtain ⟨kept,actual⟩ := source_candidate cursor.index _ selected
  have check := cursor.link_forms
  rw [SClean.FormLogic.adapter] at check
  have actual' : SClean.Position.target (SClean.Position.point cursor.index) = .memory load .x rt 6 (.offset offset) := by
    simpa only [Certificate.source,SClean.Position.target] using actual
  rw [actual',kept] at check
  unfold SClean.FormLogic.check at check
  split at check
  · simp only [Bool.true_and,Bool.false_eq_true] at check
  · rename_i sourceInstruction sourceLoad sourceOffset rawEqual
    simp only [Bool.and_eq_true,decide_eq_true_eq] at check
    have same := check.1.1.2
    have reg := congrArg (fun instruction => match instruction with | .memory _ _ register _ _ => register | _ => 31) same
    simp only [rawEqual] at reg
    exact False.elim (ordinary reg)
  · simp only [Bool.not_true,Bool.false_or,Bool.and_eq_true,SClean.Links.ordinary] at check
    have absent := (Bool.and_eq_true_iff.mp check.2).2
    intro member
    rw [List.contains_iff_mem.mpr member] at absent
    contradiction

end STune.Split.Safety
