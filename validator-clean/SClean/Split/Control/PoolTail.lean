import SClean.Split.Control.References
import Validator.Showcase.LaneLemmas
import SClean.DecodeFacts

/-!
[observed] The two literal images have the same 78-word constant tail,
including the three final padding bytes (literal_tail below).
[inferred] Equality on that larger read domain suffices for control reasoning
without asserting access permission for the padding bytes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — read the actual placed literal words, including their padding.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

set_option maxHeartbeats 0 in
theorem literal_tail : SPromote.promotedImage.words.drop 8985 = cleanImage.words.drop 6027 := by
  decide +kernel

theorem tail_word (index : Nat) (bound : index < 78) :
    SPromote.promotedImage.words[8985+index]'(by rw [SPromote.DecodeFacts.word_count]; omega) =
      cleanImage.words[6027+index]'(by rw [DecodeFacts.word_count]; omega) := by
  have same := congrArg (fun words : List (BitVec 32) => words[index]?) literal_tail
  simpa only [List.getElem?_drop,
    List.getElem?_eq_getElem (show 8985+index < SPromote.promotedImage.words.length by rw [SPromote.DecodeFacts.word_count]; omega),
    List.getElem?_eq_getElem (show 6027+index < cleanImage.words.length by rw [DecodeFacts.word_count]; omega),
    Option.some.injEq] using same

theorem placed_byte (words : List (BitVec 32)) (base : Addr) (memory : Mem)
    (placed : Placed words base memory) (word : Nat) (within : word < words.length)
    (byte : Nat) (bound : byte < 4) :
    memory (base+BitVec.ofNat 64 (4*word)+BitVec.ofNat 64 byte) =
      (words[word]).extractLsb' (8*byte) 8 := by
  have value := congrArg (fun value : BitVec 32 => value.extractLsb' (8*byte) 8) (placed word within)
  simpa only [Showcase.readLE_byte memory (base+BitVec.ofNat 64 (4*word)) 4 byte bound] using value

theorem placed_pool_tail (sourceBase targetBase : Addr) (source target : Mem)
    (sourcePlaced : Placed SPromote.promotedImage.words sourceBase source)
    (targetPlaced : Placed cleanImage.words targetBase target) :
    ∀ i, i < 312 →
      source (sourceBase+BitVec.ofNat 64 35940+BitVec.ofNat 64 i) =
        target (targetBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) := by
  intro i bound
  have wordBound : i/4 < 78 := by omega
  have byteBound : i%4 < 4 := Nat.mod_lt _ (by decide)
  have left := placed_byte SPromote.promotedImage.words sourceBase source sourcePlaced (8985+i/4)
    (by rw [SPromote.DecodeFacts.word_count]; omega) (i%4) byteBound
  have right := placed_byte cleanImage.words targetBase target targetPlaced (6027+i/4)
    (by rw [DecodeFacts.word_count]; omega) (i%4) byteBound
  rw [tail_word (i/4) wordBound] at left
  have sourceAddress : sourceBase+BitVec.ofNat 64 (4*(8985+i/4))+BitVec.ofNat 64 (i%4) =
      sourceBase+BitVec.ofNat 64 35940+BitVec.ofNat 64 i := by
    have arithmetic : 4*(8985+i/4)+i%4 = 35940+i := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,arithmetic,BitVec.ofNat_add,←BitVec.add_assoc]
  have targetAddress : targetBase+BitVec.ofNat 64 (4*(6027+i/4))+BitVec.ofNat 64 (i%4) =
      targetBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i := by
    have arithmetic : 4*(6027+i/4)+i%4 = 24108+i := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,arithmetic,BitVec.ofNat_add,←BitVec.add_assoc]
  rw [sourceAddress] at left
  rw [targetAddress] at right
  exact left.trans right.symm

#print axioms literal_tail
#print axioms placed_pool_tail
end SClean.Split.Control
