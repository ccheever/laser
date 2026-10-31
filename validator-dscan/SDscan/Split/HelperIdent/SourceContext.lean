import SDscan.Split.HelperIdent.WriteScope
import SDscan.Split.HelperIdent.Context
import SShape.Split.Control.Proof

/-! [inferred] Real source paths retain the store monitor from their proved
compiler antecedent. Returning-path uniqueness ties it to the frozen Run.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no added target-path or prefix premise.
-/
namespace SDscan.Split.HelperIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure SourcePath (run : Run 0) (code : List Arm64.Instr) : Prop where
  located : Word.Located SShape.shapedImage code (Reference.state 0 run.a run.target)
  safe : Word.Safe code (Reference.state 0 run.a run.target)
  scope : WriteScope.Path run.a.frames code (Reference.state 0 run.a run.target)
  returned : (Word.execute code (Reference.state 0 run.a run.target)).machine.pc = run.target.machine.x 30
  observed : SShape.shapedImage.machine.observation run.a (Word.execute code (Reference.state 0 run.a run.target)) = some run.observation
  abi : ABIFrame (Reference.state 0 run.a run.target).entry.machine
    (Word.execute code (Reference.state 0 run.a run.target)).machine

theorem source_path (run : Run 0) : ∃ code, SourcePath run code := by
  let source := Reference.state 0 run.a run.target
  have entry := Reference.artifact 0 run.a run.target run.entry
  have contract := Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 0 run.a run.memory run.target run.machine
  have sourceEntry : ArtifactEntryFor lexerS3 SShape.shapedImage.toArtifact run.a source := entry
  have completion : MachineCompletion SShape.shapedImage run.a source run.observation := run.sourceCompletion
  obtain ⟨code,located,safe,returned,observed,abi,_reserved⟩ := SClean.ExecutablePath.from_completion
    lexerS3 SShape.shapedImage run.a source run.observation SShape.shaped_placement contract sourceEntry completion
  obtain ⟨old,input,_memory,state,_ir⟩ := SShape.SourceWitness.paired run.a source.machine.mem source contract machine sourceEntry
  have control := SShape.Split.Control.proof old
  have monitor := WriteScope.shaped old
  rw [input,state] at monitor
  rw [state] at control
  have small : 4*SShape.shapedImage.intentions.length < 2^64 := by
    rw [SShape.DecodeFacts.instruction_count]; decide
  have outside : ∀ index, index < SShape.shapedImage.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ source.entry.machine.x 30 := by
    intro index bound equal
    have codePC := Word.codePC_index lexerS3 SShape.shapedImage run.a SShape.shaped_placement
      sourceEntry.aligned (by rw [←sourceEntry.extent]; exact sourceEntry.noWrap) index bound
    change run.a.imageBase+BitVec.ofNat 64 (4*index) = source.machine.x 30 at equal
    rw [equal] at codePC
    exact sourceEntry.returnOutside codePC.2.1
  have same := SClean.Split.Values.returning_paths_unique SShape.shapedImage (source.entry.machine.x 30)
    code old.shaped source small outside located control.1 returned (by
      simpa only [SShape.Run.targetFinal,state] using control.2)
  rw [←same] at monitor
  exact ⟨code,located,safe,monitor,returned,observed,abi⟩

#print axioms source_path
end SDscan.Split.HelperIdent
