import SClean.Split.Control.MemoryInput
import SClean.Split.Control.FreshRows
import SClean.Split.Control.LoadReads
import SClean.Split.Control.Sequential

/-!
[inferred] Retained indirect reads choose a shared fresh value only after
proving their actual reads equal. Deleted reads create no target access.
-- @ref LLP 0002.003#34-producers — close indirect-load row semantics without assuming a read equality from fresh naming.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem row_load_deleted (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q) (nonframe : base.val ≠ 6)
    (source : Position.source cursor.index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (selectedEq : selected cursor.index = none) :
    RawResult run cursor sources target
      ⟨Symbolic.update (Tables.interpret cursor.before).source destination.val (Symbolic.atom 2 cursor.index 0),
        (Tables.interpret cursor.before).target⟩ := by
  have ordinary := memory_ordinary cursor true size destination base offset nonframe source
  have sourceValid := cursor.source_valid
  rw [source] at sourceValid
  have targetDemand := cursor.target_checked
  rw [selectedEq] at targetDemand
  refine ⟨?_,?_,?_,?_⟩
  · apply heap_no_stores run cursor sources target invariant.heap invariant.pcs
    · rw [source]; intro state; rfl
    · rw [selectedEq]; intro candidate member; cases member
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [selectedEq]
    exact load_deleted_meaning run cursor.row cursor.targetRow cursor.nextDemand (Tables.interpret cursor.before) cursor.index cursor.stable
      sources target invariant.meaning size destination base offset scalar nonframe ordinary sourceValid.checked targetDemand
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [source,selectedEq]
    exact data_load_origins run cursor.block.context cursor.index sources target invariant.origins cursor.row size destination base offset
      scalar ordinary (ClassifiedOrigins.names _ cursor.row cursor.links) false
  · left
    apply sequential_route run sources target cursor.row cursor.index cursor.bounds.2.2 invariant.pcs cursor.coordinates.2
      (Position.source cursor.index) rfl cursor.source_valid
    · rw [source]; rfl
    · rw [selectedEq]; intro candidate member; cases member

theorem row_load_retained (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q) (nonframe : base.val ≠ 6)
    (source : Position.source cursor.index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (selectedEq : selected cursor.index = some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (readShape : Symbolic.same ((Tables.interpret cursor.before).source base.val) ((Tables.interpret cursor.before).target base.val) = true ∨
      (size = .b ∧ offset = 0 ∧ Symbolic.poolAddress ((Tables.interpret cursor.before).source base.val) ((Tables.interpret cursor.before).target base.val) = true)) :
    RawResult run cursor sources target
      ⟨Symbolic.update (Tables.interpret cursor.before).source destination.val (Symbolic.atom 2 cursor.index 0),
        Symbolic.update (Tables.interpret cursor.before).target destination.val (Symbolic.atom 2 cursor.index 0)⟩ := by
  have ordinary := memory_ordinary cursor true size destination base offset nonframe source
  have sourceValid := cursor.source_valid
  rw [source] at sourceValid
  have targetDemand := cursor.target_checked
  rw [selectedEq] at targetDemand
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have input := memory_input run cursor sources target invariant true size destination base offset nonframe source
  have reads : destination.val ∈ cursor.targetRow.out → ∀ placement,
      LoadInterpretation.value (sources placement).machine size base offset = LoadInterpretation.value target.machine size base offset := by
    intro demanded
    rcases readShape with address | ⟨byte,zero,pool⟩
    · have borrowed := cursor.borrowed
      rw [source,selectedEq] at borrowed
      exact ordinary_load_reads run sources target invariant.heap cursor.row cursor.targetRow cursor.nextDemand
        (Tables.interpret cursor.before) invariant.meaning size destination base offset scalar nonframe ordinary
        sourceValid.checked targetDemand address borrowed input.1 input.2 demanded
    · subst size
      subst offset
      have allowed : ∀ placement, FragmentV1Machine.AccessAllowed (sources placement) ⟨true,(sources placement).machine.x base,1⟩ := by
        intro placement
        have one := input.1 placement
        change FragmentV1Machine.AccessAllowed (sources placement) ⟨true,(sources placement).machine.x base+0#64,1⟩ at one
        rw [BitVec.add_zero] at one
        exact one
      have scope : ∀ placement : Placement run, SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val)
          SPromote.Context.proposal.taken ⟨true,(sources placement).machine.x base,1⟩ := by
        intro placement
        have one := input.2 placement
        change SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val) SPromote.Context.proposal.taken
          ⟨true,(sources placement).machine.x base+0#64,1⟩ at one
        rw [BitVec.add_zero] at one
        exact one
      exact pool_load_reads run sources target invariant.heap cursor.row cursor.targetRow cursor.nextDemand
        (Tables.interpret cursor.before) invariant.meaning destination base nonframe ordinary sourceValid.checked targetDemand pool allowed scope
  refine ⟨?_,?_,?_,?_⟩
  · apply heap_no_stores run cursor sources target invariant.heap invariant.pcs
    · rw [source]; intro state; rfl
    · rw [selectedEq]; intro candidate member state; cases List.mem_singleton.mp member; rfl
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [selectedEq]
    have meaning := load_retained_meaning run cursor.row (TargetEffects.row cursor.row cursor.targetRow effect)
      (Tables.interpret cursor.before) cursor.index cursor.stable sources target invariant.meaning size destination base offset scalar nonframe ordinary
      sourceValid.checked targetEffects reads
    simpa only [TargetEffects.row,optional] using meaning
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [source,selectedEq]
    exact data_load_origins run cursor.block.context cursor.index sources target invariant.origins cursor.row size destination base offset
      scalar ordinary (ClassifiedOrigins.names _ cursor.row cursor.links) true
  · left
    apply sequential_route run sources target cursor.row cursor.index cursor.bounds.2.2 invariant.pcs cursor.coordinates.2
      (Position.source cursor.index) rfl cursor.source_valid
    · rw [source]; rfl
    · rw [selectedEq]; intro candidate member; cases List.mem_singleton.mp member; rfl

#print axioms row_load_deleted
#print axioms row_load_retained
end SClean.Split.Control
