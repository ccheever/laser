import SShape.Split.Rows
import STune.SourceWitness
import STune.Split.Control.Proof
import SClean.Split.Values.PathUnique

/-! [inferred] Recover actual tuned-prefix facts from its independently closed
control proof. No other shape row is imported or assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain source provenance across the new image step.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem tuned_run (run : Run) : ∃ old : STune.Run,
    old.a = run.a ∧ old.target = Reference.state run.a run.target ∧ old.tuned = run.instructions := by
  let source := Reference.state run.a run.target
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  have entry := Reference.artifact run.a run.target run.entry
  obtain ⟨old,input,_memory,target,_ir⟩ := STune.SourceWitness.paired run.a source.machine.mem source contract machine entry
  refine ⟨old,input,target,?_⟩
  have control := STune.Split.Control.proof old
  rw [target] at control
  apply SClean.Split.Values.returning_paths_unique STune.tunedImage (source.entry.machine.x 30)
    old.tuned run.instructions source
  · rw [STune.DecodeFacts.instruction_count]
    decide
  · intro index bound equal
    have code := Word.codePC_index lexerS3 STune.tunedImage run.a STune.tuned_placement entry.aligned
      (by rw [←entry.extent]; exact entry.noWrap) index bound
    have snapshot : source.entry.input.imageBase = run.a.imageBase := rfl
    rw [snapshot] at equal
    rw [equal] at code
    exact entry.returnOutside code.2.1
  · exact control.1
  · exact run.located
  · simpa only [STune.Run.targetFinal,target] using control.2
  · exact run.returned

end SShape.Split.Control
