import SClean.PromotionCompletion
import SClean.SourceScope

/-!
[inferred] Instantiate the strengthened promotion composition with the closed
original scope adapters. Every admitted promoted caller has an actual safe,
located and classified path, matched with its frozen-IR observation. The old
inline scope is used as an input to a checked trace transfer, not relabeled.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover actual promoted access provenance additively from the original proof.
-/
namespace SClean.PromotionWitness
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 SPromote.promotedImage.machine.mem SPromote.promotedImage.machine.initialized SPromote.promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 SPromote.promotedImage.toArtifact a target) :
    ∃ ir fuel result observation instructions,
      entryStart lexerS3 a memory = .ok ir ∧ Showcase.FragmentV1.run lexerS3 fuel ir = result ∧
      observeResult a result = some observation ∧
      Word.Located SPromote.promotedImage instructions target ∧ Word.Safe instructions target ∧
      SPromote.AccessClass.Path a.frames a.imageBase SPromote.Context.proposal.taken instructions target ∧
      (Word.execute instructions target).machine.pc = target.entry.machine.x 30 ∧
      SPromote.promotedImage.machine.observation a (Word.execute instructions target) = some observation ∧
      ABIFrame target.entry.machine (Word.execute instructions target).machine := by
  obtain ⟨ir,fuel,result,observation,started,ran,observed,_irSafe,_irImmutable,sourceCompletion⟩ :=
    SPromote.ShiftedCompletion.source a memory target contract machine entry
  obtain ⟨instructions,located,safe,scope,returned,machineObserved,abi⟩ :=
    PromotionCompletion.path (SPromote.ShiftedInput.source a) a (SPromote.ShiftedEntry.state a target) target observation
      (SPromote.ShiftedContract.input a memory target contract machine entry)
      (SPromote.ContractMemory.machine a memory target contract machine)
      (SPromote.ShiftedEntry.artifact a target entry) entry rfl (SPromote.ShiftedInput.observation a) rfl rfl rfl
      (SPromote.ShiftedBoundary.related a memory target contract machine entry)
      (SPromote.ShiftedBoundary.regions a memory target contract entry) sourceCompletion
      (SourceScope.access_scope a memory target contract machine entry)
  exact ⟨ir,fuel,result,observation,instructions,started,ran,observed,located,safe,scope,returned,machineObserved,abi⟩

#print axioms paired
end SClean.PromotionWitness
