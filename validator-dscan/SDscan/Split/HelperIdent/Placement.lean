import SDscan.Split.HelperIdent.LocalDecode

/-! [inferred] Standard path completion machinery applies to stage 1 after
supplying the proved local intention list. No execution claim is static metadata.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain exact fetching, safety and ABI obligations.
-/
namespace SDscan.Split.HelperIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem local_word_count : localImage.words.length = 6105 := word_count 1

theorem local_bitmap (j : Nat) (bound : j < localImage.words.length) :
    localImage.codeBitmap[j]? = some (decide (j < localImage.codeWords)) := by
  have sourceBound : j < SShape.shapedImage.words.length := by
    rw [SShape.DecodeFacts.word_count,local_word_count] at *
    exact bound
  exact SShape.shaped_placement.2.2.2.2.2.1 j sourceBound

theorem local_placement : ImagePlacement lexerS3 localImage := by
  obtain ⟨compatibleCheck,bitmapPrefixCheck,wordBound,poolBound,laws⟩ := static 1
  have shared : FragmentV1Machine.PlacementLaws localImage.toArtifact localImage.codeWords := {
    codeNonempty := laws.1
    codeBound := wordBound
    bitmap := local_bitmap
    pools := fun off member => ⟨poolBound off member,laws.2.1 off member⟩
    disjoint := laws.2.2 }
  refine ⟨compatible 1,?_,wordBound,rfl,rfl,local_bitmap,?_,?_,?_,poolBound,local_reserved,shared⟩
  · rw [local_instruction_count]
    rfl
  · intro j bound
    exact decodePrefix_get localImage.words localImage.intentions local_decode j bound
  · intro node member
    contradiction
  · intro site member
    contradiction

#print axioms local_placement
end SDscan.Split.HelperIdent
