import SClean.ReferenceWitness
import SClean.ExecutablePath
import SClean.IRComplete

/-!
[inferred] Every admitted clean caller now has a located safe promoted source
path and an actual clean-input frozen-IR run with the same observation. The
cleaned-machine path itself remains to be constructed by the cleanup checker.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the concrete shared path and IR witnesses needed by final cleanup composition.
-/
namespace SClean.ReferencePath
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ base, ReferenceEntry.Space a base target ∧ ∃ instructions ir fuel result observation,
      Word.Located SPromote.promotedImage instructions (ReferenceEntry.state a base target) ∧
      Word.Safe instructions (ReferenceEntry.state a base target) ∧
      (Word.execute instructions (ReferenceEntry.state a base target)).machine.pc = (ReferenceEntry.state a base target).entry.machine.x 30 ∧
      SPromote.promotedImage.machine.observation (ReferenceEntry.input a base)
        (Word.execute instructions (ReferenceEntry.state a base target)) = some observation ∧
      ABIFrame (ReferenceEntry.state a base target).entry.machine (Word.execute instructions (ReferenceEntry.state a base target)).machine ∧
      entryStart lexerS3 a memory = .ok ir ∧ Showcase.FragmentV1.run lexerS3 fuel ir = result ∧ observeResult a result = some observation ∧
      AccessSafe lexerS3 a fuel ir ∧ ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem := by
  obtain ⟨base,space,sourceIR,fuel,sourceResult,observation,started,ran,observed,completed⟩ := ReferenceWitness.paired a memory target contract machine entry
  have sourceContract := ReferenceContract.admitted a memory target contract machine entry space
  have sourceArtifact := ReferenceEntry.artifact a base target space entry
  obtain ⟨instructions,located,safe,returned,machineObserved,abi,_reserved⟩ := ExecutablePath.from_completion lexerS3 SPromote.promotedImage
    (ReferenceEntry.input a base) (ReferenceEntry.state a base target) observation SPromote.promoted_placement sourceContract sourceArtifact completed
  obtain ⟨ir,result,cleanStarted,cleanRan,cleanObserved,irSafe,irImmutable⟩ :=
    IRComplete.transport a memory target contract machine entry base space sourceIR started fuel sourceResult observation ran observed
  exact ⟨base,space,instructions,ir,fuel,result,observation,located,safe,returned,machineObserved,abi,cleanStarted,cleanRan,cleanObserved,irSafe,irImmutable⟩

#print axioms paired
end SClean.ReferencePath
