import SClean.ReferenceScopedPath
import SClean.PathCompletion
import SPromote.CompletionUnique

/-!
[inferred] The stronger actual promoted footprint is now available without a
new hypothesis on callers. Only cleanup of that classified machine path is
assumed here. The resulting Refines statement retains the exact universal
entry, initialization, observation and ABI requirements.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — isolate the outstanding concrete cleanup simulation after closing promoted scope transport.
-/
namespace SClean
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ScopedCleanupPathLift : Prop := ∀ a memory target,
  InputContract lexerS3 a memory →
  MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target →
  ArtifactEntryFor lexerS3 cleanImage.toArtifact a target →
  ∀ base, ReferenceEntry.Space a base target → ∀ observation instructions,
    Word.Located SPromote.promotedImage instructions (ReferenceEntry.state a base target) →
    Word.Safe instructions (ReferenceEntry.state a base target) →
    SPromote.AccessClass.Path a.frames (BitVec.ofNat 64 base) SPromote.Context.proposal.taken instructions (ReferenceEntry.state a base target) →
    (Word.execute instructions (ReferenceEntry.state a base target)).machine.pc = (ReferenceEntry.state a base target).entry.machine.x 30 →
    SPromote.promotedImage.machine.observation (ReferenceEntry.input a base) (Word.execute instructions (ReferenceEntry.state a base target)) = some observation →
    ABIFrame (ReferenceEntry.state a base target).entry.machine (Word.execute instructions (ReferenceEntry.state a base target)).machine →
    ∃ cleaned, Word.Located cleanImage cleaned target ∧ Word.Safe cleaned target ∧
      (Word.execute cleaned target).machine.pc = target.entry.machine.x 30 ∧
      cleanImage.machine.observation a (Word.execute cleaned target) = some observation ∧
      ABIFrame target.entry.machine (Word.execute cleaned target).machine


theorem lexer_clean_refines_of_scoped_path_lift (liftPath : ScopedCleanupPathLift) : Refines lexerS3 cleanImage.toArtifact := by
  refine ⟨SPromote.lexer_promoted_refines.1,clean_compatible,clean_coverage,?_⟩
  intro a memory target contract machine entry
  obtain ⟨base,space,instructions,ir,irFuel,irResult,observation,located,safe,scope,returned,observed,abi,
    started,irRun,irObserved,irSafe,irImmutable⟩ := ReferenceScopedPath.paired a memory target contract machine entry
  obtain ⟨cleaned,cleanLocated,cleanSafe,cleanReturned,cleanObserved,cleanAbi⟩ :=
    liftPath a memory target contract machine entry base space observation instructions located safe scope returned observed abi
  have completion := PathCompletion.complete a target cleaned observation entry
    (SPromote.ContractMemory.machine a memory target contract machine) cleanLocated cleanSafe cleanReturned cleanObserved cleanAbi
  obtain ⟨fuel,final,run,normal,machineObserved,dataSafe,fetched,external,sp,link,immutable,framed,reserved⟩ := completion
  have snapshot := (PathCompletion.snapshot a target entry).2.2
  have rawLink : cleanImage.machine.linkRestored target final := by
    change final.machine.x 30 = target.machine.x 30
    rw [←snapshot]
    exact link
  refine ⟨ir,started,⟨entry.extent,entry.placed,irFuel,fuel,irResult,final,observation,
    irRun,irObserved,run,normal,machineObserved,irSafe,irImmutable,dataSafe,fetched,external,sp,rawLink,immutable⟩,?_⟩
  intro otherFuel otherFinal otherRun otherExternal
  obtain ⟨_budgets,finals⟩ := SPromote.CompletionUnique.equal cleanImage.words target fuel otherFuel final otherFinal run otherRun external otherExternal
  subst otherFinal
  rw [snapshot] at framed
  exact ⟨framed,by simpa only [←_budgets] using reserved⟩

#print axioms lexer_clean_refines_of_scoped_path_lift
end SClean
