import SPromote.ImageTail
import SPromote.ObservationInput

/-!
[inferred] Shift the source image base by the eighteen inserted target words;
public buffers, the private arena and actual canonical pool pointers stay equal.
-- @ref LLP 0002.003#118-s4-the-route — transport raw entry metadata without renaming data addresses.
-/
namespace SPromote.ShiftedInput
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def source (a : EntryInput) : EntryInput := {a with imageBase := a.imageBase+72, imageBytes := 4*9045}

theorem observation (a : EntryInput) : ObservationInput.Same (source a) a := ⟨rfl,rfl,rfl,rfl⟩

theorem pool_entries (a : EntryInput) :
    SInline.inlineRecipeImage.poolOffsets.map (fun pool => (⟨pool.name,(source a).imageBase+BitVec.ofNat 64 pool.offset⟩ : PoolPlacement)) =
      promotedImage.poolOffsets.map (fun pool => (⟨pool.name,a.imageBase+BitVec.ofNat 64 pool.offset⟩ : PoolPlacement)) := by
  change SInline.inlineRecipeImage.poolOffsets.map (fun pool => (⟨pool.name,(a.imageBase+72)+BitVec.ofNat 64 pool.offset⟩ : PoolPlacement)) =
    (SInline.inlineRecipeImage.poolOffsets.map (fun pool => {pool with offset := pool.offset+72})).map
      (fun pool => (⟨pool.name,a.imageBase+BitVec.ofNat 64 pool.offset⟩ : PoolPlacement))
  rw [List.map_map]
  apply List.map_congr_left
  intro pool member
  change (⟨pool.name,(a.imageBase+72)+BitVec.ofNat 64 pool.offset⟩ : PoolPlacement) =
    ⟨pool.name,a.imageBase+BitVec.ofNat 64 (pool.offset+72)⟩
  congr 1
  simp only [BitVec.ofNat_add]
  ac_rfl

theorem base_value (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) :
    (source a).imageBase.toNat = a.imageBase.toNat+72 := by
  exact Lower.add_toNat a.imageBase 72 (by omega)

theorem no_wrap (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) :
    (source a).imageBase.toNat+4*SInline.inlineRecipeImage.words.length ≤ 2^64 := by
  rw [base_value a nowrap,ImageTail.source_words]
  omega

theorem aligned (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) (aligned : a.imageBase.toNat%4 = 0) :
    (source a).imageBase.toNat%4 = 0 := by
  rw [base_value a nowrap]
  omega

theorem inside_target (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64) (address : Addr)
    (inside : InsideImage SInline.inlineRecipeImage.words (source a).imageBase address) :
    InsideImage promotedImage.words a.imageBase address := by
  simp only [InsideImage,ImageTail.source_words,DecodeFacts.word_count,base_value a nowrap] at inside ⊢
  omega

theorem pool_alignments : lexerS3.constants.all (fun pool => decide (72%pool.alignment = 0)) = true := by decide +kernel

theorem pool_aligned (a : EntryInput) (nowrap : a.imageBase.toNat+4*9063 ≤ 2^64)
    (aligned : ∀ pool ∈ lexerS3.constants, a.imageBase.toNat%pool.alignment = 0) :
    ∀ pool ∈ lexerS3.constants, (source a).imageBase.toNat%pool.alignment = 0 := by
  intro pool member
  have old := aligned pool member
  have delta := of_decide_eq_true (List.all_eq_true.mp pool_alignments pool member)
  rw [base_value a nowrap,Nat.add_mod,old,delta]
  simp

#print axioms no_wrap
#print axioms pool_entries
end SPromote.ShiftedInput
