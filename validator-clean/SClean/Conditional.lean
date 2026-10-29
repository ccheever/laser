import SClean.IRComplete
import SClean.PathCompletion
import SPromote.CompletionUnique

/-!
[inferred] Fresh entry admission, IR pool relocation, image coverage and the
universal ABI conjunct are composed here. Exactly the machine-completion
transfer remains a hypothesis. This is not the unconditional lane headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the precise remaining cleanup simulation obligation without weakening Refines.
-/
namespace SClean
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ForwardSimulation : Prop := ∀ a memory target,
  InputContract lexerS3 a memory →
  MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target →
  ArtifactEntryFor lexerS3 cleanImage.toArtifact a target →
  ∀ base, ReferenceEntry.Space a base target → ∀ observation,
    MachineCompletion SPromote.promotedImage (ReferenceEntry.input a base) (ReferenceEntry.state a base target) observation →
    MachineCompletion cleanImage a target observation

theorem lexer_clean_refines_of_forward_simulation (simulation : ForwardSimulation) : Refines lexerS3 cleanImage.toArtifact := by
  refine ⟨SPromote.lexer_promoted_refines.1,clean_compatible,clean_coverage,?_⟩
  intro a memory target contract machine entry
  obtain ⟨base,space,ir,started,refined,abi⟩ := ReferenceCompletion.exists_reference a memory target contract machine entry
  rcases refined with ⟨_extent,_placed,irFuel,machineFuel,irResult,machineResult,observation,
    irRun,irObserved,machineRun,returned,machineObserved,_irSafe,_irImmutable,dataSafe,fetched,external,sp,link,immutable⟩
  have framed := abi machineFuel machineResult machineRun external
  have sourceCompletion : MachineCompletion SPromote.promotedImage (ReferenceEntry.input a base) (ReferenceEntry.state a base target) observation := by
    exact ⟨machineFuel,machineResult,machineRun,returned,machineObserved,dataSafe,fetched,external,sp,link,immutable,framed.1,framed.2⟩
  obtain ⟨cleanIR,cleanResult,cleanStart,cleanRun,cleanObserved,cleanSafe,cleanImmutable⟩ :=
    IRComplete.transport a memory target contract machine entry base space ir started irFuel irResult observation irRun irObserved
  have completion := simulation a memory target contract machine entry base space observation sourceCompletion
  obtain ⟨fuel,final,run,normal,observed,safe,fetched,external,sp,link,immutable,framed,reserved⟩ := completion
  have snapshot := (PathCompletion.snapshot a target entry).2.2
  have rawLink : cleanImage.machine.linkRestored target final := by
    change final.machine.x 30 = target.machine.x 30
    rw [←snapshot]
    exact link
  refine ⟨cleanIR,cleanStart,⟨entry.extent,entry.placed,irFuel,fuel,cleanResult,final,observation,
    cleanRun,cleanObserved,run,normal,observed,cleanSafe,cleanImmutable,safe,fetched,external,sp,rawLink,immutable⟩,?_⟩
  intro otherFuel otherFinal otherRun otherExternal
  obtain ⟨budgets,finals⟩ := SPromote.CompletionUnique.equal cleanImage.words target fuel otherFuel final otherFinal run otherRun external otherExternal
  subst otherFuel
  subst otherFinal
  rw [snapshot] at framed
  exact ⟨framed,reserved⟩

#print axioms lexer_clean_refines_of_forward_simulation
end SClean
