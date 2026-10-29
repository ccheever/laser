import STune.Run
import SClean.Split.Control.Proof
import SClean.Split.Values.PathUnique

/-!
[inferred] Every source trace in the frozen Run is exactly a projection of an
admitted promoted trace. Determinism transports the old control invariant to
this source without imposing a new premise or changing the projection.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reuse actual clean semantics and independently closed provenance.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem clean_run (run : Run) : ∃ old : SClean.Split.Run,
    old.a = run.a ∧ old.target = Reference.state run.a run.target ∧ old.cleaned = run.instructions := by
  let source := Reference.state run.a run.target
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  have entry := Reference.artifact run.a run.target run.entry
  obtain ⟨base,space,instructions,ir,fuel,result,observation,located,safe,scope,returned,observed,abi,
    _started,_ran,_irObserved,_irSafe,_immutable⟩ := SClean.ReferenceScopedPath.paired run.a source.machine.mem source contract machine entry
  let old : SClean.Split.Run := {
    a := run.a, memory := source.machine.mem, target := source, base := base,
    observation := observation, instructions := instructions,
    contract := contract, machine := machine, entry := entry, space := space,
    located := located, safe := safe, scope := scope, returned := returned, observed := observed, abi := abi }
  have control := SClean.Split.Control.proof old
  refine ⟨old,rfl,rfl,?_⟩
  apply SClean.Split.Values.returning_paths_unique SClean.cleanImage (source.entry.machine.x 30)
    old.cleaned run.instructions source
  · rw [SClean.DecodeFacts.instruction_count]
    decide
  · intro index bound equal
    have code := Word.codePC_index lexerS3 SClean.cleanImage run.a SClean.clean_placement entry.aligned
      (by rw [←entry.extent]; exact entry.noWrap) index bound
    have snapshot : source.entry.input.imageBase = run.a.imageBase := rfl
    rw [snapshot] at equal
    rw [equal] at code
    exact entry.returnOutside code.2.1
  · exact control.1
  · exact run.located
  · exact control.2
  · exact run.returned

#print axioms clean_run
end STune.Split.Control
