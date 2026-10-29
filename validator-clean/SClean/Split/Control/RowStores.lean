import SClean.Split.Control.MemoryInput
import SClean.Split.Control.FreshRows
import SClean.Split.Control.MemorySteps
import SClean.Split.Control.Ordinary
import SClean.Split.Control.Sequential

/-!
[inferred] An actual common indirect store updates the public heap, resets
private names conservatively, and preserves every saved return origin by its
classified footprint. No target safety row is assumed.
-- @ref LLP 0002.003#34-producers — compose actual store values, byte writes and protected saved-link words.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem row_store (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q) (nonframe : base.val ≠ 6)
    (source : Position.source cursor.index = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (selectedEq : selected cursor.index = some (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (addressEqual : Symbolic.same ((Tables.interpret cursor.before).source base.val) ((Tables.interpret cursor.before).target base.val) = true)
    (valueEqual : Symbolic.same ((Tables.interpret cursor.before).source input.val) ((Tables.interpret cursor.before).target input.val) = true)
    (shared : cursor.row.out.all (fun q => if 100000 ≤ q then
      Symbolic.same ((Tables.interpret cursor.before).source q) ((Tables.interpret cursor.before).target q) else true) = true) :
    RawResult run cursor sources target
      ⟨StoreInterpretation.reset false cursor.index cursor.row.out (Tables.interpret cursor.before).source,
        StoreInterpretation.reset true cursor.index cursor.row.out (Tables.interpret cursor.before).target⟩ := by
  have ordinary := memory_ordinary cursor false size input base offset nonframe source
  have sourceValid := cursor.source_valid
  rw [source] at sourceValid
  have targetDemand := cursor.target_checked
  rw [selectedEq] at targetDemand
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have operands := store_operands run sources target cursor.row (TargetEffects.row cursor.row cursor.targetRow effect)
    (Tables.interpret cursor.before) invariant.meaning size input base offset nonframe ordinary sourceValid.checked targetEffects addressEqual valueEqual
  have inputScope := (memory_input run cursor sources target invariant false size input base offset nonframe source).2
  have names := ClassifiedOrigins.names _ cursor.row cursor.links
  have nowrap := run.entry.frameNoWrap
  change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
  have memories : ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (nextSources cursor sources placement) (nextTarget cursor target) := by
    rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [selectedEq]
    exact store_memory run sources target invariant.heap size input base offset scalar operands
  have events : ∀ placement, Arm64.Conformance.stores (Position.source cursor.index) (sources placement).machine =
      Arm64.Conformance.stores (Position.source cursor.index) target.machine := by
    intro placement
    rw [source]
    exact SPromote.MemoryResources.stores (sources placement).machine target.machine false size input base offset (operands placement).1
  have stores := selected_store_safe run sources target invariant.heap cursor.index cursor.bounds.2.2 invariant.pcs.1 events
  refine ⟨heap_advance run sources target invariant.heap cursor.index cursor.bounds.2.2 invariant.pcs.1 memories stores,?_,?_,?_⟩
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [selectedEq]
    have meaning := store_meaning run cursor.row (TargetEffects.row cursor.row cursor.targetRow effect)
      (Tables.interpret cursor.before) cursor.index cursor.stable sources target invariant.meaning size input base offset scalar nonframe ordinary
      sourceValid.checked targetEffects addressEqual valueEqual shared
    simpa only [TargetEffects.row,optional] using meaning
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [source,selectedEq]
    have after : ∀ q, Links.after (Links.atRow cursor.block.context cursor.index) cursor.row
        (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) q =
        SPromote.Abstract.lookup q (Links.atRow cursor.block.context cursor.index).known := by
      intro q
      rw [LinksSound.after]
      exact SPromote.OriginMemory.after _ _ false size input base offset ordinary q
    have preserved := fun placement => ClassifiedOrigins.store
      (ControlExecution.origin (BitVec.ofNat 64 placement.val) (host run)) (ControlExecution.targetOrigin run.a.imageBase (host run))
      run.a.frames (BitVec.ofNat 64 placement.val) _ (sources placement).machine target.machine size input base offset scalar nowrap names
      (inputScope placement) (operands placement).1 (invariant.origins.source placement) invariant.origins.target
    refine ⟨?_,?_⟩
    · intro placement q tag known
      rw [after q] at known
      exact (preserved placement).1 q tag known
    · intro q tag known
      rw [after q] at known
      exact (preserved ⟨run.base,run.space⟩).2 q tag known
  · left
    apply sequential_route run sources target cursor.row cursor.index cursor.bounds.2.2 invariant.pcs cursor.coordinates.2
      (Position.source cursor.index) rfl cursor.source_valid
    · rw [source]; rfl
    · rw [selectedEq]; intro candidate member; cases List.mem_singleton.mp member; rfl

#print axioms row_store
end SClean.Split.Control
