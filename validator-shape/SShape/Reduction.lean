import SShape.Endpoint
import SShape.PathCompletion
import SPromote.CompletionUnique

/-! [inferred] One remaining semantic premise; no admission or image premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the exact frozen refinement follows from actual path lifting.
-/
namespace SShape
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ShapedPathLift : Prop := ∀ run : Run,
  Word.Located shapedImage run.shaped run.target ∧ Word.Safe run.shaped run.target ∧
  run.targetFinal.machine.pc = run.target.entry.machine.x 30 ∧
  shapedImage.machine.observation run.a run.targetFinal = some run.observation ∧
  ABIFrame run.target.entry.machine run.targetFinal.machine

theorem lexer_shaped_refines_of_path_lift (liftPath : ShapedPathLift) :
    Refines lexerS3 shapedImage.toArtifact := by
  refine ⟨STune.lexer_tuned_refines.1,shaped_compatible,shaped_coverage,?_⟩
  intro a memory target contract machine entry
  obtain ⟨run,aEq,memoryEq,targetEq,ir,irFuel,irResult,started,irRun,irObserved,irSafe,irImmutable⟩ :=
    SourceWitness.paired a memory target contract machine entry
  obtain ⟨located,safe,returned,observed,abi⟩ := liftPath run
  have completion := PathCompletion.complete run.a run.target run.shaped run.observation run.entry
    (SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine)
    located safe returned observed abi
  rw [aEq,targetEq] at completion
  obtain ⟨fuel,final,ran,normal,machineObserved,dataSafe,fetched,external,sp,link,immutable,framed,reserved⟩ := completion
  have snapshot := (PathCompletion.snapshot a target entry).2.2
  have rawLink : shapedImage.machine.linkRestored target final := by
    change final.machine.x 30 = target.machine.x 30
    rw [←snapshot]
    exact link
  refine ⟨ir,started,⟨entry.extent,entry.placed,irFuel,fuel,irResult,final,run.observation,
    irRun,irObserved,ran,normal,machineObserved,irSafe,irImmutable,dataSafe,fetched,external,sp,rawLink,immutable⟩,?_⟩
  intro otherFuel otherFinal otherRun otherExternal
  obtain ⟨budgets,finals⟩ := SPromote.CompletionUnique.equal shapedImage.words target fuel otherFuel final otherFinal ran otherRun external otherExternal
  subst otherFinal
  rw [snapshot] at framed
  exact ⟨framed,by simpa only [←budgets] using reserved⟩

#print axioms lexer_shaped_refines_of_path_lift
end SShape
