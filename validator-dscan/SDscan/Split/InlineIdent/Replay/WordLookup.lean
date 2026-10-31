import SDscan.Split.InlineIdent.Replay.Memory

/-! [inferred] Relate the chunk getters to the actual flattened placed image words.
-- @ref LLP 0002.003#34-producers — unchanged-word checks must reach the words fetched from memory.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_flat_chunk (chunks : List (Array (BitVec 32))) (chunk offset : Nat)
    (bound : chunk < chunks.length) (inside : offset < (chunks[chunk]!).size)
    (prior : ∀ before, before < chunk → (chunks[before]!).size = 64) :
    (chunks.flatMap Array.toList)[64*chunk+offset]? = (chunks[chunk]!).toList[offset]? := by
  induction chunks generalizing chunk with
  | nil => simp at bound
  | cons head rest ih =>
    cases chunk with
    | zero =>
      simp only [Nat.mul_zero,Nat.zero_add,List.getElem!_cons_zero,List.flatMap_cons]
      exact List.getElem?_append_left (by simpa using inside)
    | succ chunk =>
      have first : head.size = 64 := by simpa only [List.getElem!_cons_zero] using prior 0 (by omega)
      have subtract : 64*(chunk+1)+offset-head.toList.length = 64*chunk+offset := by rw [Array.length_toList,first]; omega
      rw [List.flatMap_cons,List.getElem?_append_right (by rw [Array.length_toList,first]; omega),subtract]
      simp only [List.getElem!_cons_succ]
      apply ih chunk (by simp only [List.length_cons] at bound; omega)
        (by simpa only [List.getElem!_cons_succ] using inside)
      intro before small
      simpa only [List.getElem!_cons_succ] using prior (before+1) (by omega)

theorem replay_chunk_sizes : ∀ stage : Fin 5, (ImageData.chunks stage).size = 96 ∧
    ∀ chunk : Fin 96, ((ImageData.chunks stage)[chunk.val]!).size = if chunk.val = 95 then 25 else 64 := by decide +kernel

theorem replay_image_word (stage : Fin 5) (index : Nat) (bound : index < 6105) :
    (imageAt stage).words[index]! = WordTransport.wordAt stage index := by
  have sizes := replay_chunk_sizes stage
  have chunkBound : index/64 < 96 := by omega
  have offsetBound : index%64 < ((ImageData.chunks stage)[index/64]!).size := by
    rw [sizes.2 ⟨index/64,chunkBound⟩]
    change index%64 < if index/64 = 95 then 25 else 64
    split <;> omega
  have chunkActual : index/64 < (ImageData.chunks stage).size := by rw [sizes.1]; exact chunkBound
  have chunks : (ImageData.chunks stage).toList[index/64]! = (ImageData.chunks stage)[index/64]! := by
    simp only [List.getElem!_eq_getElem?_getD,Array.getElem?_toList,Array.getElem?_eq_getElem chunkActual,Option.getD_some,getElem!_pos (ImageData.chunks stage) (index/64) chunkActual]
  have flattened := replay_flat_chunk (ImageData.chunks stage).toList (index/64) (index%64)
    (by rw [Array.length_toList,sizes.1]; exact chunkBound) (by rw [chunks]; exact offsetBound) (by
      intro before small
      have beforeBound : before < 96 := by omega
      have prior := sizes.2 ⟨before,beforeBound⟩
      change ((ImageData.chunks stage)[before]!).size = if before = 95 then 25 else 64 at prior
      rw [if_neg (by omega)] at prior
      have actual : before < (ImageData.chunks stage).size := by rw [sizes.1]; exact beforeBound
      simpa only [List.getElem!_eq_getElem?_getD,Array.getElem?_toList,Array.getElem?_eq_getElem actual,Option.getD_some,getElem!_pos (ImageData.chunks stage) before actual] using prior)
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  rw [arithmetic,chunks] at flattened
  change ((ImageData.chunks stage).toList.flatMap Array.toList)[index]! = WordTransport.wordAt stage index
  rw [List.getElem!_eq_getElem?_getD,flattened]
  simp [WordTransport.wordAt,Array.getD,offsetBound]

#print axioms replay_image_word
end SDscan.Split.InlineIdent
