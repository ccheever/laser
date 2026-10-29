import SClean.Conditional
import SClean.ExecutablePath

/-!
[inferred] Reduce the remaining machine transfer to a precise path obligation.
Actual promoted completion supplies the source path; the existing cleaned
placement theorem discharges fetch, ghost, immutable memory and universal ABI
obligations once a located safe cleaned path and endpoint are constructed.
This interface remains unproved for the concrete cleanup certificate.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — isolate the outstanding operational cleanup theorem without weakening the headline.
-/
namespace SClean
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def CleanupPathLift : Prop := ∀ a memory target,
  InputContract lexerS3 a memory →
  MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target →
  ArtifactEntryFor lexerS3 cleanImage.toArtifact a target →
  ∀ base, ReferenceEntry.Space a base target → ∀ observation instructions,
    Word.Located SPromote.promotedImage instructions (ReferenceEntry.state a base target) →
    Word.Safe instructions (ReferenceEntry.state a base target) →
    (Word.execute instructions (ReferenceEntry.state a base target)).machine.pc = (ReferenceEntry.state a base target).entry.machine.x 30 →
    SPromote.promotedImage.machine.observation (ReferenceEntry.input a base) (Word.execute instructions (ReferenceEntry.state a base target)) = some observation →
    ABIFrame (ReferenceEntry.state a base target).entry.machine (Word.execute instructions (ReferenceEntry.state a base target)).machine →
    ∃ cleaned, Word.Located cleanImage cleaned target ∧ Word.Safe cleaned target ∧
      (Word.execute cleaned target).machine.pc = target.entry.machine.x 30 ∧
      cleanImage.machine.observation a (Word.execute cleaned target) = some observation ∧
      ABIFrame target.entry.machine (Word.execute cleaned target).machine

theorem forward_simulation_of_path_lift (liftPath : CleanupPathLift) : ForwardSimulation := by
  intro a memory target contract machine entry base space observation sourceCompletion
  have sourceContract := ReferenceContract.admitted a memory target contract machine entry space
  have sourceEntry := ReferenceEntry.artifact a base target space entry
  obtain ⟨instructions,located,safe,returned,observed,abi,_reserved⟩ := ExecutablePath.from_completion lexerS3 SPromote.promotedImage
    (ReferenceEntry.input a base) (ReferenceEntry.state a base target) observation SPromote.promoted_placement sourceContract sourceEntry sourceCompletion
  obtain ⟨cleaned,cleanLocated,cleanSafe,cleanReturned,cleanObserved,cleanAbi⟩ :=
    liftPath a memory target contract machine entry base space observation instructions located safe returned observed abi
  exact PathCompletion.complete a target cleaned observation entry (SPromote.ContractMemory.machine a memory target contract machine)
    cleanLocated cleanSafe cleanReturned cleanObserved cleanAbi

theorem lexer_clean_refines_of_path_lift (liftPath : CleanupPathLift) : Refines lexerS3 cleanImage.toArtifact :=
  lexer_clean_refines_of_forward_simulation (forward_simulation_of_path_lift liftPath)

#print axioms lexer_clean_refines_of_path_lift
end SClean
