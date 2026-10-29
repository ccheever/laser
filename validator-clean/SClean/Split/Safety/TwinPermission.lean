import SClean.Split.Safety.ShadowEntry

/-!
[inferred] Equal ordinary accesses in two admitted, disjoint placements
cannot acquire permission from either image. The shared caller-region
witness follows from both actual permissions, not from address equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover named ordinary-read provenance by disjoint safe references.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem shadow_region_avoids_reference (run : Run) (region : Region)
    (member : region ∈ entryRegions lexerS3 (shadowInput run)) (address : Addr)
    (inside : (BitVec.ofNat 64 run.base).toNat ≤ address.toNat ∧
      address.toNat < (BitVec.ofNat 64 run.base).toNat+36252) : ¬region.Contains address := by
  intro shadowInside
  rw [ReferenceEntry.base_value run.space] at inside
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at shadowInside
  change region ∈ entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run)) at member
  rw [ReferenceContract.split] at member
  rcases List.mem_append.mp member with fixed | special
  · have gap := run.space.separate region (List.mem_append_left _ fixed)
    omega
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
    rcases special with rfl | rfl
    · change (BitVec.ofNat 64 (shadowBase run)).toNat ≤ address.toNat ∧
        address.toNat < (BitVec.ofNat 64 (shadowBase run)).toNat+36252 at shadowInside
      rw [shadow_base_value] at shadowInside
      dsimp [shadowBase] at shadowInside
      omega
    · change (ReferenceContract.pool (shadowBase run)).base.toNat ≤ address.toNat ∧
        address.toNat < (ReferenceContract.pool (shadowBase run)).base.toNat+309 at shadowInside
      rw [shadow_pool_base] at shadowInside
      dsimp [shadowBase] at shadowInside
      omega

theorem common_range_of_shadow (run : Run) (source other : FragmentV1Machine.State)
    (event : Lower.Access) (positive : 0 < event.bytes)
    (sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base))
    (otherRegions : other.entry.regions = entryRegions lexerS3 (shadowInput run))
    (sourceAllowed : FragmentV1Machine.AccessAllowed source event)
    (otherAllowed : FragmentV1Machine.AccessAllowed other event) : FixedRange run.a event := by
  apply fixed_range_of_not_image run source event sourceRegions positive ?_ sourceAllowed
  intro inside
  obtain ⟨_,region,member,_,lower,upper,_⟩ := otherAllowed
  rw [otherRegions] at member
  exact shadow_region_avoids_reference run region member event.addr inside ⟨lower,by omega⟩

end SClean.Split.Safety
