import SClean.Split.Rows
import SClean.EndpointObservation
import SClean.EndpointABI

/-!
[inferred] Assembly only: none of the four outstanding rows is assumed true
by a declaration or replaced by an execution override. The shared witness is
Run.cleaned, so separately proved existential paths cannot disagree.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble the exact conditional headline using standard axioms only.
-/
namespace SClean.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem scoped_path_lift_of_rows
    (control : ControlRow) (safety : SafetyRow) (memory : MemoryRow) (values : ValuesRow) :
    ScopedCleanupPathLift := by
  intro a bytes target contract machine entry base space observation instructions located safe scope returned observed abi
  let run : Run := ⟨a,bytes,target,base,observation,instructions,contract,machine,entry,space,
    located,safe,scope,returned,observed,abi⟩
  have controls := control run
  have memories := memory run
  have registers := values run
  refine ⟨run.cleaned,controls.1,safety run,controls.2,?_,?_⟩
  · exact EndpointObservation.machine a base run.sourceFinal run.targetFinal
      registers.1 memories.1 memories.2 observation observed
  · exact EndpointABI.frame a base target run.sourceFinal run.cleaned entry controls.1
      abi registers.2.2 registers.2.1

theorem lexer_clean_refines_of_rows
    (control : ControlRow) (safety : SafetyRow) (memory : MemoryRow) (values : ValuesRow) :
    Refines lexerS3 cleanImage.toArtifact :=
  lexer_clean_refines_of_scoped_path_lift (scoped_path_lift_of_rows control safety memory values)

example : ControlRow → SafetyRow → MemoryRow → ValuesRow →
    Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 SClean.cleanImage.toArtifact :=
  lexer_clean_refines_of_rows

#print axioms scoped_path_lift_of_rows
#print axioms lexer_clean_refines_of_rows
end SClean.Split
