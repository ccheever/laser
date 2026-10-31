import SDscan.Split.Line.Fetch

/-! [inferred] Relate chunk-getter certificates to actual image words
without normalizing the entire 6,105-word image at every source visit.
-- @ref LLP 0002.003#34-producers — checked local data must describe the actual placed image.
-/
namespace SDscan.Split.Line
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem flatten_get {α : Type} (chunks : List (List α)) (block offset width : Nat)
    (bound : block < chunks.length)
    (lengths : ∀ i, i < block → (chunks[i]?.getD []).length = width)
    (inside : offset < (chunks[block]?.getD []).length) :
    chunks.flatten[width*block+offset]? = (chunks[block]?.getD [])[offset]? := by
  induction block generalizing chunks with
  | zero =>
    cases chunks with
    | nil => simp at bound
    | cons first rest =>
      simp only [Nat.mul_zero,Nat.zero_add,List.getElem?_cons_zero,Option.getD_some,List.flatten_cons] at *
      exact List.getElem?_append_left inside
  | succ block ih =>
    cases chunks with
    | nil => simp at bound
    | cons first rest =>
      have firstLength : first.length = width := lengths 0 (by omega)
      have tailBound : block < rest.length := by simp only [List.length_cons] at bound; omega
      have tailLengths : ∀ i, i < block → (rest[i]?.getD []).length = width := by
        intro i before
        exact lengths (i+1) (by omega)
      have tailInside : offset < (rest[block]?.getD []).length := inside
      rw [List.flatten_cons,List.getElem?_append_right (by rw [firstLength,Nat.mul_succ]; omega),firstLength]
      have arithmetic : width*(block+1)+offset-width = width*block+offset := by rw [Nat.mul_succ]; omega
      rw [arithmetic]
      exact ih rest tailBound tailLengths tailInside

def wordLists (stage : Fin 5) : List (List (BitVec 32)) :=
  (ImageData.chunks stage).toList.map Array.toList

theorem early_chunks : ∀ stage : Fin 5,
    (ImageData.chunks stage).size = 96 ∧
    (List.range 70).all (fun i => decide (((ImageData.chunks stage)[i]!).size = 64)) = true := by
  decide +kernel

theorem early_length (stage : Fin 5) (index : Nat) (bound : index < 70) :
    ((wordLists stage)[index]?.getD []).length = 64 := by
  have size := (early_chunks stage).1
  have checked := of_decide_eq_true (List.all_eq_true.mp (early_chunks stage).2 index (List.mem_range.mpr bound))
  have within : index < (ImageData.chunks stage).size := by omega
  simpa only [wordLists,List.getElem?_map,Array.getElem?_toList,Array.getElem?_eq_getElem within,
    Option.map_some,Option.getD_some,Array.length_toList,getElem!_pos (ImageData.chunks stage) index within] using checked

theorem word_getter (stage : Fin 5) (index : Nat) (bound : index < 4480) :
    (imageAt stage).words[index]! = WordTransport.wordAt stage index := by
  have chunkBound : index/64 < 70 := by omega
  have listBound : index/64 < (wordLists stage).length := by
    simp only [wordLists,List.length_map,Array.length_toList]
    rw [(early_chunks stage).1]
    omega
  have pin := flatten_get (wordLists stage) (index/64) (index%64) 64 listBound
    (fun i hi => early_length stage i (by omega))
    (by rw [early_length stage (index/64) chunkBound]; omega)
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  rw [arithmetic] at pin
  have outer : index/64 < (ImageData.chunks stage).size := by rw [(early_chunks stage).1]; omega
  have inner : index%64 < ((ImageData.chunks stage)[index/64]!).size := by
    have len := of_decide_eq_true (List.all_eq_true.mp (early_chunks stage).2 (index/64) (List.mem_range.mpr chunkBound))
    rw [len]; omega
  rw [List.getElem!_eq_getElem?_getD]
  change (((ImageData.chunks stage).toList.flatMap Array.toList)[index]?).getD 0 = _
  rw [List.flatMap_def]
  change ((wordLists stage).flatten[index]?).getD 0 = _
  rw [pin]
  simp only [wordLists,List.getElem?_map,Array.getElem?_toList,Array.getElem?_eq_getElem outer,
    Option.map_some,Option.getD_some,WordTransport.wordAt,getElem!_pos (ImageData.chunks stage) (index/64) outer,
    Array.getD_eq_getD_getElem?,Array.getElem?_toList]

#print axioms word_getter
end SDscan.Split.Line
