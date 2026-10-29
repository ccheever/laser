import STune.Sound
import STune.DecodeFacts
import SClean.TargetLookup

/-!
[inferred] Target instruction lookups use the exact complete tuned image,
including the same final partial code chunk used by its placement theorem.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect rewrite certificates to actual target fetches.
-/
namespace STune.Lookup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem block_count : bundle.code.size = 70 := by decide +kernel

def shapeCheck : Bool := bundle.code.zipIdx.all (fun (part,index) =>
  decide (part.size = min 64 (4419-64*index)))
theorem shape_checked : shapeCheck = true := by decide +kernel

theorem block_size (index : Nat) (bound : index < bundle.code.size) :
    (bundle.code[index]).size = min 64 (4419-64*index) := by
  have checked := Array.all_eq_true.mp shape_checked index (by simpa only [Array.size_zipIdx] using bound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,decide_eq_true_eq] using checked

def chunks : List (List Arm64.Instr) := bundle.code.toList.map Array.toList

theorem chunk_found (index : Nat) (bound : index < bundle.code.size) :
    chunks[index]? = some (bundle.code[index]).toList := by
  simp only [chunks,List.getElem?_map,Array.getElem?_toList,Array.getElem?_eq_getElem bound,Option.map_some]

theorem flatten_eq : chunks.flatten = tunedImage.intentions := by
  simp only [chunks,tunedImage,List.flatMap]

theorem instruction (index : Nat) (bound : index < 4419) :
    Certificate.target index = tunedImage.intentions[index]?.getD (.branch false 0) := by
  let blockIndex := index/64
  let offset := index%64
  have blockBound : blockIndex < bundle.code.size := by
    rw [block_count]
    dsimp [blockIndex]
    omega
  have offsetBound : offset < (bundle.code[blockIndex]).size := by
    rw [block_size blockIndex blockBound]
    dsimp [offset,blockIndex]
    omega
  have size : SPromote.Chunks.prefixSize chunks blockIndex = 64*blockIndex := by
    apply SPromote.Chunks.prefix_uniform chunks blockIndex 64
    · simp only [chunks,List.length_map,Array.length_toList]
      omega
    · intro other less part found
      have otherBound : other < bundle.code.size := Nat.lt_trans less blockBound
      have same : part = (bundle.code[other]).toList :=
        Option.some.inj (found.symm.trans (chunk_found other otherBound))
      rw [same,Array.length_toList,block_size other otherBound]
      dsimp only [blockIndex] at less
      omega
  have position : 64*blockIndex+offset = index := by dsimp [blockIndex,offset]; omega
  have flat := SPromote.Chunks.flatten_lookup chunks blockIndex offset _ (chunk_found blockIndex blockBound)
    (by simpa only [Array.length_toList] using offsetBound)
  rw [size,position,flatten_eq] at flat
  unfold Certificate.target
  change (bundle.code[blockIndex]?.getD #[])[offset]?.getD (.branch false 0) = _
  simp only [Array.getElem?_eq_getElem blockBound,Option.getD_some]
  rw [flat]
  simp only [Array.getElem?_toList]

theorem source (index : Nat) (bound : index < 6027) :
    Certificate.source index = SClean.cleanImage.intentions[index]?.getD (.branch false 0) :=
  SClean.TargetLookup.instruction index bound

theorem target (index : Nat) (bound : index < 4419) :
    tunedImage.intentions[index]? = some (Certificate.target index) := by
  have inside : index < tunedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have found := instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at found
  rw [List.getElem?_eq_getElem inside,found]

#print axioms instruction
end STune.Lookup
