import SPromote.Chunks
import SPromote.InstanceCheck
import SPromote.Context

/-!
[inferred] The context certificate's chunked source instruction is the actual
instruction at the same index in the proved inline image. Native snapshots
supply candidate data only; the two complete-list equalities were kernel checked.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind semantic source steps to the existing proved image.
-/
namespace SPromote.SourceLookup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem block_size (index : Nat) (bound : index < Static.blocks.size) :
    (Static.blocks[index]).code.size = min 64 (8967-64*index) := by
  have checked := Array.all_eq_true.mp InstanceCheck.block_layout index bound
  simp only [Array.getElem_zipIdx,Nat.zero_add,Bool.and_eq_true,beq_iff_eq] at checked
  simpa only [InstanceCheck.source_code_size] using checked.1.2

def chunks : List (List Arm64.Instr) := Static.blocks.toList.map (fun block => block.code.toList)

theorem flatten_eq : chunks.flatten = SInline.inlineRecipeImage.intentions := by
  rw [←InstanceCheck.source_code_eq, BatchFacts.source_chunks_eq]
  simp only [chunks,List.flatMap]

theorem chunk_found (index : Nat) (bound : index < Static.blocks.size) :
    chunks[index]? = some (Static.blocks[index]).code.toList := by
  simp only [chunks,List.getElem?_map,Array.getElem?_toList,Array.getElem?_eq_getElem bound,Option.map_some]

theorem instruction (index : Nat) (bound : index < 8967) :
    Context.sourceInstruction index =
      SInline.inlineRecipeImage.intentions[index]?.getD (.branch false 0) := by
  let blockIndex := index/64
  let offset := index%64
  have blockBound : blockIndex < Static.blocks.size := by
    rw [BatchFacts.block_count]
    dsimp [blockIndex]
    omega
  have offsetBound : offset < (Static.blocks[blockIndex]).code.size := by
    rw [block_size blockIndex blockBound]
    dsimp [offset,blockIndex]
    omega
  have size : Chunks.prefixSize chunks blockIndex = 64*blockIndex := by
    apply Chunks.prefix_uniform chunks blockIndex 64
    · simp only [chunks,List.length_map,Array.length_toList]
      omega
    · intro other less part found
      have otherBound : other < Static.blocks.size := Nat.lt_trans less blockBound
      have same : part = (Static.blocks[other]).code.toList :=
        Option.some.inj (found.symm.trans (chunk_found other otherBound))
      rw [same,Array.length_toList,block_size other otherBound]
      dsimp only [blockIndex] at less
      omega
  have position : 64*blockIndex+offset = index := by dsimp [blockIndex,offset]; omega
  have flat := Chunks.flatten_lookup chunks blockIndex offset _ (chunk_found blockIndex blockBound)
    (by simpa only [Array.length_toList] using offsetBound)
  rw [size,position,flatten_eq] at flat
  unfold Context.sourceInstruction
  change ((Static.blocks[blockIndex]?.map (·.code)).getD #[])[offset]?.getD (.branch false 0) = _
  simp only [Array.getElem?_eq_getElem blockBound,Option.map_some,Option.getD_some]
  rw [flat]
  simp only [Array.getElem?_toList]

#print axioms instruction
end SPromote.SourceLookup
