import SPromote.ShiftedInput
import SPromote.PlacedBytes
import SPromote.Boundary

/-!
[inferred] Source overlay changes only the target code prefix. Canonical pool
and padding bytes are equal by the checked complete image tails.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — relate arbitrary placed target memory to its shifted source overlay.
-/
namespace SPromote.OverlayRelation
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem outside_code (a : EntryInput) (memory : Mem)
    (placed : Placed promotedImage.words a.imageBase memory)
    (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) (address : Addr)
    (outside : ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+4*8985)) :
    Overlay SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a).imageBase memory address = memory address := by
  unfold Overlay
  split
  · rename_i inside
    have sourceBase := ShiftedInput.base_value a nowrap
    have sourceSize := ImageTail.source_words
    change (ShiftedInput.source a).imageBase.toNat ≤ address.toNat ∧
      address.toNat < (ShiftedInput.source a).imageBase.toNat+4*SInline.inlineRecipeImage.words.length at inside
    rw [sourceBase,sourceSize] at inside
    let offset := address.toNat-a.imageBase.toNat
    have lower : 4*8985 ≤ offset := by dsimp only [offset]; omega
    have upper : offset < 4*promotedImage.words.length := by rw [DecodeFacts.word_count]; dsimp only [offset]; omega
    have addressEq : a.imageBase+BitVec.ofNat 64 offset = address := by
      apply BitVec.eq_of_toNat_eq
      rw [Lower.add_toNat a.imageBase offset (by rw [DecodeFacts.word_count] at upper; omega)]
      dsimp only [offset]
      omega
    have targetByte := PlacedBytes.byte promotedImage.words a.imageBase memory placed offset upper
    rw [addressEq] at targetByte
    have sourceOffset : address.toNat-(ShiftedInput.source a).imageBase.toNat = offset-72 := by
      rw [sourceBase]
      dsimp only [offset]
      omega
    change (SInline.inlineRecipeImage.words[(address.toNat-(ShiftedInput.source a).imageBase.toNat)/4]?.getD 0).extractLsb'
      (8*((address.toNat-(ShiftedInput.source a).imageBase.toNat)%4)) 8 = memory address
    rw [sourceOffset]
    exact (ImageTail.byte offset lower).trans targetByte.symm
  · rfl

theorem data (a : EntryInput) (memory : Mem) (placed : Placed promotedImage.words a.imageBase memory)
    (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) (address : Addr) (domain : Boundary.DataByte a.frames a.imageBase address) :
    Overlay SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a).imageBase memory address = memory address :=
  outside_code a memory placed nowrap address domain.2

#print axioms outside_code
end SPromote.OverlayRelation
