import Layout.Dscan.SliceG.Map
import SDscan.Split.InlineIdent.Replay.WordLookup

/-! [inferred] Chunk reads are justified against the frozen arrays before
they are used in any finite checker reduction.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — staged checks retain the literal array boundary.
-/
namespace Layout.Dscan.SliceG
open Validator
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def wordAt (index : Nat) : BitVec 32 :=
  (wordChunks[index/64]!).getD (index%64) 0

theorem chunk_sizes : wordChunks.size = 93 ∧
    ∀ chunk : Fin 93, (wordChunks[chunk.val]!).size = if chunk.val = 92 then 60 else 64 := by
  decide +kernel

theorem word_count : words.size = 5948 := by decide +kernel

theorem old_word_count : oldWords.size = 6105 := by
  exact SDscan.word_count 4

theorem word_getter (index : Nat) (bound : index < 5948) :
    words[index]! = wordAt index := by
  have sizes := chunk_sizes
  have chunkBound : index/64 < 93 := by omega
  have offsetBound : index%64 < (wordChunks[index/64]!).size := by
    rw [sizes.2 ⟨index/64,chunkBound⟩]
    change index%64 < if index/64 = 92 then 60 else 64
    split <;> omega
  have chunkActual : index/64 < wordChunks.size := by rw [sizes.1]; exact chunkBound
  have chunks : wordChunks.toList[index/64]! = wordChunks[index/64]! := by
    simp only [List.getElem!_eq_getElem?_getD,Array.getElem?_toList,
      Array.getElem?_eq_getElem chunkActual,Option.getD_some,
      getElem!_pos wordChunks (index/64) chunkActual]
  have flattened := SDscan.Split.InlineIdent.replay_flat_chunk wordChunks.toList
    (index/64) (index%64)
    (by rw [Array.length_toList,sizes.1]; exact chunkBound)
    (by rw [chunks]; exact offsetBound) (by
      intro before small
      have beforeBound : before < 93 := by omega
      have prior := sizes.2 ⟨before,beforeBound⟩
      change (wordChunks[before]!).size = if before = 92 then 60 else 64 at prior
      rw [ite_eq_right (by omega)] at prior
      have actual : before < wordChunks.size := by rw [sizes.1]; exact beforeBound
      simpa only [List.getElem!_eq_getElem?_getD,Array.getElem?_toList,
        Array.getElem?_eq_getElem actual,Option.getD_some,
        getElem!_pos wordChunks before actual] using prior)
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  rw [arithmetic,chunks] at flattened
  change (wordChunks.toList.flatMap Array.toList).toArray[index]! = wordAt index
  rw [List.getElem!_toArray,List.getElem!_eq_getElem?_getD,flattened]
  simp [wordAt,Array.getD,offsetBound]

def oldRead (index : Nat) : Option (BitVec 32) :=
  if index < 6105 then some (SDscan.WordTransport.wordAt 4 index) else none

def newRead (index : Nat) : Option (BitVec 32) :=
  if index < 5948 then some (wordAt index) else none

theorem old_read (index : Nat) : oldWords[index]? = oldRead index := by
  by_cases bound : index < 6105
  · have actual : index < oldWords.size := by rw [old_word_count]; exact bound
    have pin : oldWords[index]! = SDscan.WordTransport.wordAt 4 index :=
      by simpa only [oldWords,oldImage,SDscan.dscanImage,List.getElem!_toArray] using
        SDscan.Split.InlineIdent.replay_image_word 4 index bound
    rw [getElem!_pos oldWords index actual] at pin
    simp only [oldRead,ite_eq_left bound,Array.getElem?_eq_getElem actual,pin]
  · simp only [oldRead,ite_eq_right bound]
    exact getElem?_neg _ _ (by rw [old_word_count]; exact bound)

theorem new_read (index : Nat) : words[index]? = newRead index := by
  by_cases bound : index < 5948
  · have actual : index < words.size := by rw [word_count]; exact bound
    have pin := word_getter index bound
    rw [getElem!_pos words index actual] at pin
    simp only [newRead,ite_eq_left bound,Array.getElem?_eq_getElem actual,pin]
  · simp only [newRead,ite_eq_right bound]
    exact getElem?_neg _ _ (by rw [word_count]; exact bound)

#print axioms old_read
#print axioms new_read
end Layout.Dscan.SliceG
