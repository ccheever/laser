import SPromote.ShiftedInput
import SPromote.SafetyTransfer
import SPromote.FrameRuntime

/-!
[inferred] Shifting the image changes only its readonly region. The first six
regions and all canonical pool placements are identical.
-- @ref LLP 0002.003#118-s4-the-route — transport region coverage and entry initialization across the shifted image.
-/
namespace SPromote.ShiftedRegions
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def fixedRegions (p : Program) (a : EntryInput) : List Region :=
  [⟨p.entry.source,.source,a.source,a.n+p.entry.paddingBytes,1,false⟩,
   ⟨p.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩,
   ⟨p.entry.refusals,.refusals,a.refusals,240,4,true⟩,
   ⟨p.entry.levels,.levels,a.scratch,p.entry.levelCount*p.entry.levelStride,8,true⟩,
   ⟨p.entry.saved,.saved,a.scratch+BitVec.ofNat 64 (p.entry.levelCount*p.entry.levelStride),p.entry.levelCount*p.entry.levelStride,8,true⟩,
   privateFrameRegion p a]

def image (a : EntryInput) : Region := ⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩

theorem split (p : Program) (a : EntryInput) : entryRegions p a = fixedRegions p a ++ image a :: poolRegions p a := rfl

theorem shifted_fixedRegions (p : Program) (a : EntryInput) : fixedRegions p (ShiftedInput.source a) = fixedRegions p a := rfl

theorem shifted_pools (p : Program) (a : EntryInput) : poolRegions p (ShiftedInput.source a) = poolRegions p a := rfl

theorem image_mem (p : Program) (a : EntryInput) : image a ∈ entryRegions p a := by
  rw [split]
  exact List.mem_append_right _ List.mem_cons_self

theorem initialized_image (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64)
    (extent : a.imageBytes = 4*9063) (address : Addr)
    (outside : ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+4*8985)) :
    (!((image (ShiftedInput.source a)).writable) && decide ((image (ShiftedInput.source a)).base.toNat ≤ address.toNat) &&
      decide (address.toNat < (image (ShiftedInput.source a)).base.toNat+(image (ShiftedInput.source a)).bytes)) =
    (!(image a).writable && decide ((image a).base.toNat ≤ address.toNat) && decide (address.toNat < (image a).base.toNat+(image a).bytes)) := by
  apply Bool.eq_iff_iff.mpr
  simp only [image,Bool.not_false,Bool.true_and,Bool.and_eq_true,decide_eq_true_eq]
  change ((ShiftedInput.source a).imageBase.toNat ≤ address.toNat ∧ address.toNat < (ShiftedInput.source a).imageBase.toNat+4*9045) ↔
    (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+a.imageBytes)
  rw [ShiftedInput.base_value a nowrap,extent]
  omega

theorem initialized (p : Program) (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64)
    (extent : a.imageBytes = 4*9063) (address : Addr)
    (outside : ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+4*8985)) :
    entryInitialized p (ShiftedInput.source a) address = entryInitialized p a address := by
  simp only [entryInitialized,split,shifted_fixedRegions,shifted_pools,List.any_append,List.any_cons]
  rw [initialized_image a nowrap extent address outside]

theorem covers (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) (extent : a.imageBytes = 4*9063) :
    ∀ region ∈ entryRegions p (ShiftedInput.source a), ∃ other ∈ entryRegions p a,
      other.NoWrap ∧ other.base.toNat ≤ region.base.toNat ∧ region.base.toNat+region.bytes ≤ other.base.toNat+other.bytes ∧
      other.role = region.role ∧ (region.writable = true → other.writable = true) := by
  intro region member
  rw [split,shifted_fixedRegions,shifted_pools] at member
  simp only [List.mem_append,List.mem_cons] at member
  rcases member with common | rfl | pool
  · have old : region ∈ entryRegions p a := by rw [split]; exact List.mem_append_left _ common
    exact ⟨region,old,(contract.2.2.2.2.2.2.1 region old).1,Nat.le_refl _,Nat.le_refl _,rfl,fun h => h⟩
  · refine ⟨image a,image_mem p a,(contract.2.2.2.2.2.2.1 _ (image_mem p a)).1,?_,?_,rfl,?_⟩
    · change a.imageBase.toNat ≤ (ShiftedInput.source a).imageBase.toNat
      rw [ShiftedInput.base_value a nowrap]
      omega
    · change (ShiftedInput.source a).imageBase.toNat+4*9045 ≤ a.imageBase.toNat+a.imageBytes
      rw [ShiftedInput.base_value a nowrap,extent]
      omega
    · intro impossible
      contradiction
  · have old : region ∈ entryRegions p a := by rw [split]; exact List.mem_append_right _ (List.mem_cons_of_mem _ pool)
    exact ⟨region,old,(contract.2.2.2.2.2.2.1 region old).1,Nat.le_refl _,Nat.le_refl _,rfl,fun h => h⟩

theorem frame_outside_code (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (extent : a.imageBytes = 4*9063) (offset : Nat) (bound : offset < 25904) :
    ¬ (a.imageBase.toNat ≤ (a.frames+BitVec.ofNat 64 offset).toNat ∧
      (a.frames+BitVec.ofNat 64 offset).toNat < a.imageBase.toNat+4*8985) := by
  have separate := privateFrameRegion_disjoint contract (image_mem lexerS3 a) (by change BufferRole.constant ≠ .frames; decide)
  have frameNoWrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 a)).1
  simp only [privateFrameRegion,FrameRuntime.extent,Region.NoWrap] at frameNoWrap
  have address := PrivateMemory.byte_toNat a.frames offset 25904 frameNoWrap bound
  simp only [privateFrameRegion,image,FrameRuntime.extent,Region.Disjoint,extent] at separate
  rw [address]
  omega

#print axioms initialized
#print axioms covers
end SPromote.ShiftedRegions
