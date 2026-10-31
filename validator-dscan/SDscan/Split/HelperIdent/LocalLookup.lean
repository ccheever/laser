import SDscan.Split.HelperIdent.Placement
import SDscan.Split.HelperIdent.TypeData

/-! [inferred] Chunked target instruction lookups avoid reducing the complete
4,359-word intention list during contextual replay.
-- @ref LLP 0002.003#34-producers — connect chunk getters to actual placed instructions.
-/
namespace SDscan.Split.HelperIdent.Lookup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def codeAt (index : Nat) : Arm64.Instr :=
  ((codeChunks[index/64]?.getD #[])[index%64]?).getD (.branch false 0)

theorem block_count : codeChunks.size = 69 := by decide +kernel

def shapeCheck : Bool := codeChunks.zipIdx.all (fun (part,index) =>
  decide (part.size = min 64 (4359-64*index)))
theorem shape_checked : shapeCheck = true := by decide +kernel

theorem block_size (index : Nat) (bound : index < codeChunks.size) :
    (codeChunks[index]).size = min 64 (4359-64*index) := by
  have checked := Array.all_eq_true.mp shape_checked index (by simpa only [Array.size_zipIdx] using bound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,decide_eq_true_eq] using checked

def chunks : List (List Arm64.Instr) := codeChunks.toList.map Array.toList

theorem chunk_found (index : Nat) (bound : index < codeChunks.size) :
    chunks[index]? = some (codeChunks[index]).toList := by
  simp only [chunks,List.getElem?_map,Array.getElem?_toList,Array.getElem?_eq_getElem bound,Option.map_some]

theorem flatten_eq : chunks.flatten = localImage.intentions := by
  simp only [chunks,localImage,List.flatMap]

theorem instruction (index : Nat) (bound : index < 4359) :
    codeAt index = localImage.intentions[index]?.getD (.branch false 0) := by
  let blockIndex := index/64
  let offset := index%64
  have blockBound : blockIndex < codeChunks.size := by
    rw [block_count]
    dsimp [blockIndex]
    omega
  have offsetBound : offset < (codeChunks[blockIndex]).size := by
    rw [block_size blockIndex blockBound]
    dsimp [offset,blockIndex]
    omega
  have size : SPromote.Chunks.prefixSize chunks blockIndex = 64*blockIndex := by
    apply SPromote.Chunks.prefix_uniform chunks blockIndex 64
    · simp only [chunks,List.length_map,Array.length_toList]
      omega
    · intro other less part found
      have otherBound : other < codeChunks.size := Nat.lt_trans less blockBound
      have same : part = (codeChunks[other]).toList :=
        Option.some.inj (found.symm.trans (chunk_found other otherBound))
      rw [same,Array.length_toList,block_size other otherBound]
      dsimp only [blockIndex] at less
      omega
  have position : 64*blockIndex+offset = index := by dsimp [blockIndex,offset]; omega
  have flat := SPromote.Chunks.flatten_lookup chunks blockIndex offset _ (chunk_found blockIndex blockBound)
    (by simpa only [Array.length_toList] using offsetBound)
  rw [size,position,flatten_eq] at flat
  unfold codeAt
  change (codeChunks[blockIndex]?.getD #[])[offset]?.getD (.branch false 0) = _
  simp only [Array.getElem?_eq_getElem blockBound,Option.getD_some]
  rw [flat]
  simp only [Array.getElem?_toList]

theorem target (index : Nat) (bound : index < 4359) :
    localImage.intentions[index]? = some (codeAt index) := by
  have inside : index < localImage.intentions.length := by rw [local_instruction_count]; exact bound
  have found := instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at found
  rw [List.getElem?_eq_getElem inside,found]

#print axioms target
end SDscan.Split.HelperIdent.Lookup
