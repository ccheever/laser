import SClean.PromotionWitness
import SClean.ReferenceContract
import SClean.IRComplete

/-!
[inferred] Every admitted clean caller has a fresh promoted reference path
with the stronger actual access classification, and a matching safe frozen-IR
completion at the clean pool placement. This closes the source-footprint
adapter; constructing the actual cleaned machine path remains open.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — combine fresh entry, preserved promoted scope and complete IR pool relocation.
-/
namespace SClean.ReferenceScopedPath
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
      SPromote.AccessClass.Path a.frames (BitVec.ofNat 64 base) SPromote.Context.proposal.taken instructions (ReferenceEntry.state a base target) ∧
      (Word.execute instructions (ReferenceEntry.state a base target)).machine.pc = (ReferenceEntry.state a base target).entry.machine.x 30 ∧
      SPromote.promotedImage.machine.observation (ReferenceEntry.input a base)
        (Word.execute instructions (ReferenceEntry.state a base target)) = some observation ∧
      ABIFrame (ReferenceEntry.state a base target).entry.machine (Word.execute instructions (ReferenceEntry.state a base target)).machine ∧
      entryStart lexerS3 a memory = .ok ir ∧ Showcase.FragmentV1.run lexerS3 fuel ir = result ∧ observeResult a result = some observation ∧
      AccessSafe lexerS3 a fuel ir ∧ ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem := by
  obtain ⟨base,space,sourceArtifact⟩ := ReferenceEntry.exists_artifact a memory target contract entry
  have sourceContract := ReferenceContract.admitted a memory target contract machine entry space
  obtain ⟨sourceIR,fuel,sourceResult,observation,instructions,started,ran,observed,located,safe,scope,returned,machineObserved,abi⟩ :=
    PromotionWitness.paired (ReferenceEntry.input a base) (ReferenceEntry.state a base target).machine.mem
      (ReferenceEntry.state a base target) sourceContract (ReferenceEntry.machine a base memory target machine) sourceArtifact
  obtain ⟨ir,result,cleanStarted,cleanRan,cleanObserved,irSafe,irImmutable⟩ :=
    IRComplete.transport a memory target contract machine entry base space sourceIR started fuel sourceResult observation ran observed
  exact ⟨base,space,instructions,ir,fuel,result,observation,located,safe,scope,returned,machineObserved,abi,cleanStarted,cleanRan,cleanObserved,irSafe,irImmutable⟩

#print axioms paired
end SClean.ReferenceScopedPath
