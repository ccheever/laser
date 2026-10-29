import STune.Split.Rows
import SClean.ReferenceScopedPath
import SClean.Split.Safety.Proof
import SClean.Split.Control.Proof
import SClean.Split.Values.PathUnique

/-!
[inferred] Recover a classified promoted antecedent of the arbitrary clean
trace in Run. Returning located paths are unique, so no premise about the
new target is introduced by choosing the earlier layer's canonical witness.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — reuse closed clean-layer proofs without strengthening the frozen Run.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_antecedent (run : Run) :
    ∃ old : SClean.Split.Run, old.a = run.a ∧
      old.target = Reference.state run.a run.target ∧ old.cleaned = run.instructions := by
  let state := Reference.state run.a run.target
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  have artifact := Reference.artifact run.a run.target run.entry
  obtain ⟨base,space,instructions,ir,fuel,result,observation,located,safe,scope,returned,observed,abi,_⟩ :=
    SClean.ReferenceScopedPath.paired run.a state.machine.mem state contract machine artifact
  let old : SClean.Split.Run := ⟨run.a,state.machine.mem,state,base,observation,instructions,
    contract,machine,artifact,space,located,safe,scope,returned,observed,abi⟩
  refine ⟨old,rfl,rfl,?_⟩
  have control := SClean.Split.Control.proof old
  apply SClean.Split.Values.returning_paths_unique SClean.cleanImage (state.entry.machine.x 30)
    old.cleaned run.instructions state
  · rw [SClean.DecodeFacts.instruction_count]
    decide
  · intro index bound equal
    have inside := Word.codePC_index lexerS3 SClean.cleanImage run.a SClean.clean_placement
      artifact.aligned (by rw [←artifact.extent]; exact artifact.noWrap) index bound
    change run.a.imageBase+BitVec.ofNat 64 (4*index) = state.machine.x 30 at equal
    rw [equal] at inside
    exact artifact.returnOutside inside.2.1
  · exact control.1
  · exact run.located
  · exact control.2
  · exact run.returned

end STune.Split.Safety
