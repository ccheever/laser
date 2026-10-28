import SPromote.ImagePlacement
import SPromote.SourcePlacement

/-!
[observed] The source and target retain identical canonical pool and padding
words. [inferred] Their eighteen-word code-length difference accounts for the
source-base shift; no identifier data or alternate pool is introduced.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind shifted image overlays to their complete canonical tails.
-/
namespace SPromote.ImageTail
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem source_words : SInline.inlineRecipeImage.words.length = 9045 := by decide +kernel

theorem source_entry : SInline.inlineRecipeImage.entryOffset = 0 := by decide +kernel

theorem equal : SInline.inlineRecipeImage.words.drop 8967 = promotedImage.words.drop 8985 := by decide +kernel

theorem word (index : Nat) : SInline.inlineRecipeImage.words[8967+index]? = promotedImage.words[8985+index]? := by
  have same := congrArg (fun words : List (BitVec 32) => words[index]?) equal
  simpa only [List.getElem?_drop] using same

theorem byte (offset : Nat) (lower : 4*8985 ≤ offset) :
    (SInline.inlineRecipeImage.words[(offset-72)/4]?.getD 0).extractLsb' (8*((offset-72)%4)) 8 =
      (promotedImage.words[offset/4]?.getD 0).extractLsb' (8*(offset%4)) 8 := by
  have sourceIndex : (offset-72)/4 = 8967+(offset/4-8985) := by omega
  have targetIndex : offset/4 = 8985+(offset/4-8985) := by omega
  have lane : (offset-72)%4 = offset%4 := by omega
  rw [sourceIndex,lane,word]
  exact congrArg (fun index : Nat => (promotedImage.words[index]?.getD 0).extractLsb' (8*(offset%4)) 8) targetIndex.symm

#print axioms equal
#print axioms byte
end SPromote.ImageTail
