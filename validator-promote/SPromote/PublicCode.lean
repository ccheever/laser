import SPromote.ShiftedContract
import S4Shape.Local

/-!
[inferred] Every public root byte is outside the fetchable target prefix.
Canonical pool membership uses actual artifact offsets and placement laws.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve public root inputs under source-code overlay.
-/
namespace SPromote.PublicCode
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem pool_lower (p : Program) (image : Artifact) (codeWords : Nat) (a : EntryInput) (state : FragmentV1Machine.State)
    (entry : ArtifactEntryFor p image a state) (laws : PlacementLaws image codeWords)
    (unique : ∀ left ∈ p.constants, ∀ right ∈ p.constants, left.name = right.name → left = right)
    (region : Region) (member : region ∈ poolRegions p a) : a.imageBase.toNat+4*codeWords ≤ region.base.toNat := by
  obtain ⟨pool,poolMember,matched⟩ := List.mem_filterMap.mp member
  cases found : a.pools.find? (·.name == pool.name) with
  | none => simp only [found,Option.map_none] at matched; contradiction
  | some placement =>
    have same : (⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩ : Region) = region :=
      Option.some.inj (by simpa only [found,Option.map_some] using matched)
    obtain ⟨off,offMember,base,_bytes⟩ := CanonicalPools.selected p image a state entry unique pool poolMember placement found
    have nowrap := entry.pool_noWrap off offMember
    have bound := (laws.pools off offMember).1
    rw [←same]
    change a.imageBase.toNat+4*codeWords ≤ placement.base.toNat
    rw [base,nowrap.1]
    omega

theorem fixed_separate (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (region : Region) (member : region ∈ ShiftedRegions.fixedRegions lexerS3 a) :
    region.Disjoint (ShiftedRegions.image a) := by
  have role := ShiftedCompatibility.fixed_not_constant lexerS3 a region member
  have different : region ≠ ShiftedRegions.image a := by
    intro equal
    exact role (congrArg Region.role equal)
  have compatible := contract.2.2.2.2.2.2.2.1 region
    (ShiftedCompatibility.common_member lexerS3 a region (List.mem_append_left _ member))
    _ (ShiftedRegions.image_mem lexerS3 a) different
  rcases compatible with separate | pool | pool
  · exact separate
  · exact False.elim (role pool.2.1)
  · exact False.elim (role pool.2.2.1)

theorem outside (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (address : Addr) (visible : S4Shape.Public a address) :
    ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+4*8985) := by
  obtain ⟨region,member,_role,name,inside⟩ := visible
  rw [ShiftedRegions.split] at member
  simp only [List.mem_append,List.mem_cons] at member
  rcases member with fixed | rfl | pool
  · have separate := fixed_separate a memory contract region fixed
    have extent := ShiftedBoundary.extent a target entry
    simp only [Region.Disjoint,ShiftedRegions.image,extent] at separate
    change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
    omega
  · exact False.elim (name rfl)
  · have laws : PlacementLaws promotedImage.toArtifact 8985 := promoted_placement.2.2.2.2.2.2.2.2.2.2.2
    have lower := pool_lower lexerS3 promotedImage.toArtifact 8985 a target entry laws CanonicalPools.lexer_unique region pool
    change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
    omega

theorem bytes (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) (address : Addr) (visible : S4Shape.Public a address) :
    memory address = (ShiftedEntry.state a target).machine.mem address := by
  have overlay := OverlayRelation.outside_code a target.machine.mem entry.placed (ShiftedEntry.target_no_wrap a target entry)
    address (outside a memory target contract entry address visible)
  obtain ⟨region,member,_role,_name,inside⟩ := visible
  exact (machine.1 region member address inside).symm.trans overlay.symm

theorem initialized (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (address : Addr) (visible : S4Shape.Public a address) :
    entryInitialized lexerS3 a address = entryInitialized lexerS3 (ShiftedInput.source a) address :=
  (ShiftedRegions.initialized lexerS3 a (ShiftedEntry.target_no_wrap a target entry) (ShiftedBoundary.extent a target entry)
    address (outside a memory target contract entry address visible)).symm

#print axioms outside
#print axioms bytes
end SPromote.PublicCode
