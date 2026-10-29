import SShape.Split.Rows
import STune.Split.Control.Proof
import STune.Split.Safety.Proof
import STune.SourceWitness

/-!
[inferred] Recover the independently proved tuned antecedent of this exact
source trace. Returning-path uniqueness uses actual locations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — reuse the closed source layer without a new target premise.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_antecedent (run : Run) :
    ∃ old : STune.Run, old.a = run.a ∧
      old.target = Reference.state run.a run.target ∧ old.tuned = run.instructions := by
  let source := Reference.state run.a run.target
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  have entry := Reference.artifact run.a run.target run.entry
  obtain ⟨old,input,_memory,state,_rest⟩ := STune.SourceWitness.paired run.a source.machine.mem source contract machine entry
  refine ⟨old,input,state,?_⟩
  have control := STune.Split.Control.proof old
  rw [state] at control
  apply SClean.Split.Values.returning_paths_unique STune.tunedImage (source.entry.machine.x 30)
    old.tuned run.instructions source
  · rw [STune.DecodeFacts.instruction_count]
    decide
  · intro index bound equal
    have code := Word.codePC_index lexerS3 STune.tunedImage run.a STune.tuned_placement entry.aligned
      (by rw [←entry.extent]; exact entry.noWrap) index bound
    change run.a.imageBase+BitVec.ofNat 64 (4*index) = source.machine.x 30 at equal
    rw [equal] at code
    exact entry.returnOutside code.2.1
  · exact control.1
  · exact run.located
  · simpa only [STune.Run.targetFinal,state] using control.2
  · exact run.returned

#print axioms source_antecedent
end SShape.Split.Safety
