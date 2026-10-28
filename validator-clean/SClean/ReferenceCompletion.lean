import SClean.ReferenceContract
import SPromote.Headline

/-!
[inferred] The closed promotion theorem supplies an actual complete, safe
reference run for every cleaned caller. Its observation still belongs to the
relocated input; this is not the cleaned refinement headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — instantiate the base theorem only after proving its full entry contract.
-/
namespace SClean.ReferenceCompletion
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ReferenceEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem exists_reference (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (artifactEntry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ base : Nat, Space a base target ∧ ∃ ir,
      entryStart lexerS3 (input a base) (state a base target).machine.mem = .ok ir ∧
      RefinesAt lexerS3 SPromote.promotedImage.machine (input a base) ir (state a base target) ∧
      ∀ fuel final, FragmentV1Machine.run fuel (state a base target) = some final →
        ExternalReturnOnlyAtCompletion SPromote.promotedImage.words fuel (state a base target) →
        ABIFrame (state a base target).machine final.machine ∧ ReservedConstant fuel (state a base target) := by
  obtain ⟨base,space,reference⟩ := ReferenceEntry.exists_artifact a memory target contract artifactEntry
  have admitted := ReferenceContract.admitted a memory target contract machineEntry artifactEntry space
  obtain ⟨ir,started,refined,abi⟩ := SPromote.lexer_promoted_refines.2.2.2 (input a base)
    (state a base target).machine.mem (state a base target) admitted
    (ReferenceEntry.machine a base memory target machineEntry) reference
  exact ⟨base,space,ir,started,refined,abi⟩

#print axioms exists_reference
end SClean.ReferenceCompletion
