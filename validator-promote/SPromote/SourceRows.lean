import SPromote.RawChecked

/-!
[inferred] Every source PC in the inline code prefix has a full typed source
row, a checked machine shape and an exact rewrite certificate. The generic
lookup proof uses chunk sizes rather than one semantic theorem per position.
-- @ref LLP 0002.003#118-s4-the-route — expose full source and rewrite certificates at arbitrary source PCs.
-/
namespace SPromote.SourceRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem block_sizes (index : Nat) (block : Static.Block) (inside : index < Static.blocks.size)
    (found : Static.blocks[index]? = some block) : block.rows.size = block.code.size := by
  have checked := RawChecked.block_checked index block inside found
  simp only [Static.blockCheck,Bool.and_eq_true,beq_iff_eq] at checked
  exact checked.1.symm

theorem exists_row (index : Nat) (bound : index < 8967) :
    ∃ blockIndex offset block row instruction,
      blockIndex < Static.blocks.size ∧ Static.blocks[blockIndex]? = some block ∧
      block.rows[offset]? = some row ∧ block.code[offset]? = some instruction ∧
      row.index = index ∧ Context.sourceInstruction index = instruction ∧
      RawChecked.RowValid block offset row instruction ∧
      SourceShape.rowCheck row instruction = true ∧ TargetCheck.rowCheck row instruction = true := by
  let blockIndex := index/64
  let offset := index%64
  have blockBound : blockIndex < Static.blocks.size := by
    rw [BatchFacts.block_count]
    dsimp [blockIndex]
    omega
  let block := Static.blocks[blockIndex]'blockBound
  have blockAt : Static.blocks[blockIndex]? = some block := by simp only [block,Array.getElem?_eq_getElem blockBound]
  have size : block.code.size = min 64 (8967-64*blockIndex) := SourceLookup.block_size blockIndex blockBound
  have offCode : offset < block.code.size := by rw [size]; dsimp [offset,blockIndex]; omega
  have sizes := block_sizes blockIndex block blockBound blockAt
  have offRow : offset < block.rows.size := by omega
  let row := block.rows[offset]'offRow
  let instruction := block.code[offset]'offCode
  have rowAt : block.rows[offset]? = some row := by simp only [row,Array.getElem?_eq_getElem offRow]
  have codeAt : block.code[offset]? = some instruction := by simp only [instruction,Array.getElem?_eq_getElem offCode]
  have valid := RawChecked.row_valid block offset row instruction
    (RawChecked.block_checked blockIndex block blockBound blockAt) rowAt codeAt
  have header : block.start = 64*blockIndex := by
    have checked := Array.all_eq_true.mp InstanceCheck.block_layout blockIndex blockBound
    simp only [Array.getElem_zipIdx,Nat.zero_add,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1
  have key : row.index = index := by rw [valid.key,header]; dsimp [offset,blockIndex]; omega
  refine ⟨blockIndex,offset,block,row,instruction,blockBound,blockAt,rowAt,codeAt,key,?_,valid,
    RawChecked.source_shape blockIndex block offset row instruction blockBound blockAt rowAt codeAt,
    RawChecked.rewrite blockIndex block offset row instruction blockBound blockAt rowAt codeAt⟩
  unfold Context.sourceInstruction
  change ((Static.blocks[blockIndex]?.map (·.code)).getD #[])[offset]?.getD (.branch false 0) = instruction
  simp only [blockAt,Option.map_some,Option.getD_some,codeAt]

#print axioms exists_row
end SPromote.SourceRows
