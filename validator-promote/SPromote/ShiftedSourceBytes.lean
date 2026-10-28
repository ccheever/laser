import SPromote.ContractMemory
import SPromote.OverlayRelation

/-!
[inferred] Caller source and padding bytes are disjoint from the whole target
image, so overlaying the shifted source code preserves them.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the exact UTF-8 and padding input under source overlay.
-/
namespace SPromote.ShiftedSourceBytes
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def region (a : EntryInput) : Region := ⟨lexerS3.entry.source,.source,a.source,a.n+64,1,false⟩

theorem member (a : EntryInput) : region a ∈ entryRegions lexerS3 a := List.mem_cons_self

theorem separate (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory) :
    (region a).Disjoint (ShiftedRegions.image a) := by
  have different : region a ≠ ShiftedRegions.image a := by
    intro equal
    have role := congrArg Region.role equal
    contradiction
  have compatible := contract.2.2.2.2.2.2.2.1 _ (member a) _ (ShiftedRegions.image_mem lexerS3 a) different
  rcases compatible with separate | pool | pool
  · exact separate
  · have role := pool.2.1
    contradiction
  · have role := pool.2.2.1
    contradiction

theorem byte (a : EntryInput) (target : FragmentV1Machine.State) (contract : InputContract lexerS3 a target.machine.mem)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) (index : Nat) (bound : index < a.n+64) :
    (ShiftedEntry.state a target).machine.mem (a.source+BitVec.ofNat 64 index) = target.machine.mem (a.source+BitVec.ofNat 64 index) := by
  have nowrap := (contract.2.2.2.2.2.2.1 _ (member a)).1
  have inside := Hoare.CoreRules.region_offset_contains (region a) nowrap index bound
  have separated := separate a target.machine.mem contract
  have extent := ShiftedBoundary.extent a target entry
  simp only [Region.Disjoint,region,ShiftedRegions.image,extent] at separated
  change a.source.toNat ≤ (a.source+BitVec.ofNat 64 index).toNat ∧
    (a.source+BitVec.ofNat 64 index).toNat < a.source.toNat+(a.n+64) at inside
  apply OverlayRelation.outside_code a target.machine.mem entry.placed (ShiftedEntry.target_no_wrap a target entry)
  omega

#print axioms byte
end SPromote.ShiftedSourceBytes
