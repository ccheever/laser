import SClean.Split.Control.RowControl
import SClean.Split.Control.CallShape
import SClean.CallRows

/-!
[inferred] A call selects its checked child, writes separately relocated LR
values, and carries the independently demanded data under a fresh valuation.
-- @ref LLP 0002.003#34-producers — compose actual call execution with data and return-origin invariants.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem row_call (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair) (offset : Addr) (source : Position.source cursor.index = .branch true offset)
    (checked : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) :
    RawResult run cursor sources target result := by
  have selectedEq := (selected_branch cursor.index cursor.bounds.2.2 true offset source).2
  have sourceValid := cursor.source_valid
  rw [source] at sourceValid
  have targetDemand := cursor.target_checked
  rw [selectedEq] at targetDemand
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  rw [source,selectedEq] at checked
  change some (Symbolic.Pair.mk
    (Symbolic.update (Tables.interpret cursor.before).source 30 (Symbolic.atom 8 cursor.index 0))
    (Symbolic.update (Tables.interpret cursor.before).target 30 (Symbolic.atom 9 cursor.index 0))) = some result at checked
  have same := Option.some.inj checked
  subst result
  refine ⟨?_,?_,?_,?_⟩
  · apply heap_no_stores run cursor sources target invariant.heap invariant.pcs
    · rw [source]
      intro state
      rfl
    · rw [selectedEq]
      intro candidate member state
      cases List.mem_singleton.mp member
      rfl
  · intro placement
    obtain ⟨environment,related,bases⟩ := invariant.meaning placement
    obtain ⟨nextEnvironment,meaning,preserved⟩ := CallRows.interpret cursor.row (TargetEffects.row cursor.row cursor.targetRow effect)
      (Tables.interpret cursor.before) environment cursor.index cursor.stable run.a.frames (sources placement).machine target.machine
      related offset (Position.displacement cursor.index offset) sourceValid.checked targetEffects
    refine ⟨nextEnvironment,?_,preserved _ _ bases⟩
    simpa only [TargetEffects.row,nextSources,nextTarget,source,selectedEq,optional,Word.exec] using meaning
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [source]
    exact call_origins run cursor.block.context cursor.index sources target invariant.origins cursor.row cursor.coordinates.2
      cursor.bounds.2.2 invariant.pcs offset source
  · obtain ⟨child,found⟩ := cursor.call_child offset source
    left
    rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    exact call_route run sources target cursor.row cursor.index cursor.bounds.2.2 invariant.pcs cursor.coordinates.2 offset source sourceValid child found

#print axioms row_call
end SClean.Split.Control
