import SPromote.ShiftedCompatibility
import SPromote.ShiftedSourceBytes

/-!
[inferred] Construct the full source input contract from a real target caller:
source/padding bytes survive, region metadata shrinks safely, and actual placed
canonical pools discharge the source pool-byte condition.
-- @ref LLP 0002.003#118-s4-the-route — remove the shifted-source input contract assumption from machine composition.
-/
namespace SPromote.ShiftedContract
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem regions (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    ∀ region ∈ entryRegions lexerS3 (ShiftedInput.source a), region.NoWrap ∧ region.alignment > 0 ∧ region.base.toNat%region.alignment = 0 := by
  intro region member
  rcases ShiftedCompatibility.classify lexerS3 a region member with rfl | common
  · have source := ShiftedEntry.artifact a target entry
    exact ⟨source.noWrap,by change (4 : Nat) > 0; decide,source.aligned⟩
  · exact contract.2.2.2.2.2.2.1 region (ShiftedCompatibility.common_member lexerS3 a region common)

theorem input (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    InputContract lexerS3 (ShiftedInput.source a) (ShiftedEntry.state a target).machine.mem := by
  have old := ContractMemory.machine a memory target contract machine
  have regionFacts := regions a target.machine.mem target old entry
  have pairFacts := ShiftedCompatibility.pairs a target.machine.mem target old entry
  have poolFacts := CanonicalPools.matched lexerS3 SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a) (ShiftedEntry.state a target)
    (ShiftedEntry.artifact a target entry) CanonicalPools.lexer_distinct CanonicalPools.lexer_unique
  rcases old with ⟨max,cap,capMax,scratch,utf8,padding,oldRegions,oldPairs,oldNames,oldPools⟩
  refine ⟨max,cap,capMax,scratch,?_,?_,regionFacts,pairFacts,?_,poolFacts⟩
  · change Showcase.FragmentV1.utf8 ((List.range a.n).map (fun i =>
      (ShiftedEntry.state a target).machine.mem (a.source+BitVec.ofNat 64 i))) = true
    have equal : (List.range a.n).map (fun i => (ShiftedEntry.state a target).machine.mem (a.source+BitVec.ofNat 64 i)) =
        (List.range a.n).map (fun i => target.machine.mem (a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i member
      apply ShiftedSourceBytes.byte a target (ContractMemory.machine a memory target contract machine) entry i
      have bound := List.mem_range.mp member
      omega
    rw [equal]
    exact utf8
  · intro i bound
    change (ShiftedEntry.state a target).machine.mem (a.source+BitVec.ofNat 64 (a.n+i)) = 10
    rw [ShiftedSourceBytes.byte a target (ContractMemory.machine a memory target contract machine) entry (a.n+i) (by omega)]
    exact padding i bound
  · have same : (entryRegions lexerS3 (ShiftedInput.source a)).map (·.name) = (entryRegions lexerS3 a).map (·.name) := rfl
    rw [same]
    exact oldNames

#print axioms input
end SPromote.ShiftedContract
