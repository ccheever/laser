import SDscan.Split.HelperIdent.ShapeScope
import SDscan.Split.HelperIdent.SourceContext
import SDscan.Split.HelperIdent.TypeEntry

/-! [inferred] Transfer both source monitors to the exact frozen Run path
by deterministic returning-path uniqueness, without a new row premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain actual compiler provenance at each reached source word.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem source_scope (run : Run 0) (code : List Instr) (actual : SourcePath run code) :
    ShapeScope.Output run.a code (Reference.state 0 run.a run.target) := by
  let source := Reference.state 0 run.a run.target
  have entry := Reference.artifact 0 run.a run.target run.entry
  have contract := Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 0 run.a run.memory run.target run.machine
  have sourceEntry : ArtifactEntryFor lexerS3 SShape.shapedImage.toArtifact run.a source := entry
  obtain ⟨old,input,_memory,state,_ir⟩ := SShape.SourceWitness.paired run.a source.machine.mem source contract machine sourceEntry
  have control := SShape.Split.Control.proof old
  have monitor := ShapeScope.shaped old
  rw [input,state] at monitor
  rw [state] at control
  have small : 4*SShape.shapedImage.intentions.length < 2^64 := by
    rw [SShape.DecodeFacts.instruction_count]; decide
  have outside : ∀ index, index < SShape.shapedImage.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ source.entry.machine.x 30 := by
    intro index bound
    exact Typing.host_outside run index (by rw [SShape.DecodeFacts.instruction_count] at bound; exact bound)
  have same := SClean.Split.Values.returning_paths_unique SShape.shapedImage (source.entry.machine.x 30)
    code old.shaped source small outside actual.located control.1 actual.returned (by
      simpa only [SShape.Run.targetFinal,state] using control.2)
  rw [←same] at monitor
  exact monitor

#print axioms source_scope
end SDscan.Split.HelperIdent
