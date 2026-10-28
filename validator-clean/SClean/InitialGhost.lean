import SClean.RegionMemory
import SPromote.PublicCode

/-!
[inferred] Initial ghost bits agree on the six unchanged entry regions when
image and pool placements differ. Readonly image/pool regions are disjoint
from these nonconstant regions by the actual input contract.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish initialized-byte transport at fresh reference entry.
-/
namespace SClean.InitialGhost
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pool_constant (p : Program) (a : EntryInput) (region : Region) (member : region ∈ poolRegions p a) : region.role = .constant := by
  obtain ⟨pool,present,equal⟩ := List.mem_filterMap.mp member
  cases found : a.pools.find? (·.name == pool.name) with
  | none => simp only [found,Option.map_none] at equal; contradiction
  | some place =>
    have same : (⟨pool.name,.constant,place.base,pool.bytes.length,pool.alignment,false⟩ : Region) = region :=
      Option.some.inj (by simpa only [found,Option.map_some] using equal)
    rw [←same]

theorem disjoint (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (fixed special : Region) (fixedMember : fixed ∈ SPromote.ShiftedRegions.fixedRegions p a)
    (specialMember : special ∈ entryRegions p a) (specialRole : special.role = .constant) : fixed.Disjoint special := by
  have fixedRole := SPromote.ShiftedCompatibility.fixed_not_constant p a fixed fixedMember
  have different : fixed ≠ special := by intro same; rw [same,specialRole] at fixedRole; exact fixedRole rfl
  have compatible := contract.2.2.2.2.2.2.2.1 fixed (by rw [SPromote.ShiftedRegions.split]; exact List.mem_append_left _ fixedMember)
    special specialMember different
  rcases compatible with separate | imagePool | imagePool
  · exact separate
  · exact False.elim (fixedRole imagePool.2.1)
  · exact False.elim (fixedRole imagePool.2.2.1)

theorem initialized (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (fixed : Region) (member : fixed ∈ SPromote.ShiftedRegions.fixedRegions p a) (address : Addr) (inside : fixed.Contains address) :
    entryInitialized p a address = (SPromote.ShiftedRegions.fixedRegions p a).any
      (fun r => !r.writable && decide (r.base.toNat ≤ address.toNat) && decide (address.toNat < r.base.toNat+r.bytes)) := by
  have specialFalse : (SPromote.ShiftedRegions.image a :: poolRegions p a).any
      (fun r => !r.writable && decide (r.base.toNat ≤ address.toNat) && decide (address.toNat < r.base.toNat+r.bytes)) = false := by
    apply Bool.eq_false_iff.mpr
    intro truth
    obtain ⟨special,present,accepted⟩ := List.any_eq_true.mp truth
    have specialMember : special ∈ entryRegions p a := by rw [SPromote.ShiftedRegions.split]; exact List.mem_append_right _ present
    have specialRole : special.role = .constant := by
      rcases List.mem_cons.mp present with rfl | pool
      · rfl
      · exact pool_constant p a special pool
    have separate := disjoint p a memory contract fixed special member specialMember specialRole
    simp only [Bool.and_eq_true,decide_eq_true_eq] at accepted
    change fixed.base.toNat ≤ address.toNat ∧ address.toNat < fixed.base.toNat+fixed.bytes at inside
    unfold Region.Disjoint at separate
    omega
  simp only [entryInitialized,SPromote.ShiftedRegions.split,List.any_append,specialFalse,Bool.or_false]

theorem reference (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (sourceContract : InputContract lexerS3 (ReferenceEntry.input a base) (ReferenceEntry.state a base target).machine.mem)
    (region : Region) (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) (address : Addr) (inside : region.Contains address) :
    entryInitialized lexerS3 (ReferenceEntry.input a base) address = entryInitialized lexerS3 a address := by
  rw [initialized lexerS3 a memory contract region member address inside,
    initialized lexerS3 (ReferenceEntry.input a base) _ sourceContract region (by simpa [ReferenceContract.fixed_list] using member) address inside]
  rfl

#print axioms initialized
#print axioms reference
end SClean.InitialGhost
