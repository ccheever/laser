import SPromote.SourceRows

/-!
[inferred] The full source effects, source PC and proposed constant facts share
a checked chunk coordinate. Constant-flow edges are usable only from a fact
row whose reachable flag is justified by the execution invariant.
-- @ref LLP 0002.003#118-s4-the-route — connect source constant certificates to actual source rows.
-/
namespace SPromote.AbstractRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem block_checked (index : Nat) (inside : index < Static.blocks.size) : Abstract.blockCheck index = true := by
  have checked := Array.all_eq_true.mp AbstractChecks.all_blocks_checked index (by simpa only [Array.size_range] using inside)
  simpa only [Array.getElem_range] using checked

theorem block_shapes (index : Nat) (source : Static.Block) (facts : Abstract.FactBlock)
    (inside : index < Static.blocks.size) (sourceAt : Static.blocks[index]? = some source)
    (factsAt : Abstract.factBlocks[index]? = some facts) :
    source.start = facts.start ∧ source.rows.size = facts.facts.size := by
  have checked := block_checked index inside
  unfold Abstract.blockCheck at checked
  rw [sourceAt,factsAt] at checked
  simp only [Bool.and_eq_true,beq_iff_eq] at checked
  exact checked.1

theorem row_checked (index offset : Nat) (source : Static.Block) (facts : Abstract.FactBlock)
    (row : Static.Row) (instruction : Arm64.Instr) (fact : Abstract.Facts)
    (inside : index < Static.blocks.size) (sourceAt : Static.blocks[index]? = some source)
    (factsAt : Abstract.factBlocks[index]? = some facts)
    (rowAt : source.rows[offset]? = some row) (codeAt : source.code[offset]? = some instruction)
    (factAt : facts.facts[offset]? = some fact) : Abstract.rowCheck fact row instruction = true := by
  have checked := block_checked index inside
  unfold Abstract.blockCheck at checked
  rw [sourceAt,factsAt] at checked
  simp only [Bool.and_eq_true,beq_iff_eq] at checked
  obtain ⟨bound,equal⟩ := Array.getElem?_eq_some_iff.mp rowAt
  have member := Array.all_eq_true.mp checked.2 offset (by simpa only [Array.size_zipIdx] using bound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,equal,codeAt,factAt] using member

theorem exists_row (index : Nat) (bound : index < 8967) :
    ∃ row instruction, row.index = index ∧ Context.sourceInstruction index = instruction ∧
      Static.effects instruction = some ⟨row.uses,row.definitions⟩ ∧
      row.successors = Static.successorIndices index instruction ∧
      row.call = Static.isCall instruction ∧
      SourceShape.rowCheck row instruction = true ∧ TargetCheck.rowCheck row instruction = true ∧
      Abstract.rowCheck (Abstract.atIndex index) row instruction = true := by
  obtain ⟨blockIndex,offset,source,row,instruction,inside,sourceAt,rowAt,codeAt,key,actual,valid,shape,rewrite⟩ :=
    SourceRows.exists_row index bound
  have factBound : blockIndex < Abstract.factBlocks.size := by
    rw [AbstractFacts.fact_block_count]
    rw [BatchFacts.block_count] at inside
    exact inside
  let facts := Abstract.factBlocks[blockIndex]'factBound
  have factsAt : Abstract.factBlocks[blockIndex]? = some facts := by simp only [facts,Array.getElem?_eq_getElem factBound]
  have shapes := block_shapes blockIndex source facts inside sourceAt factsAt
  have offsetBound : offset < facts.facts.size := by
    have rowBound := (Array.getElem?_eq_some_iff.mp rowAt).1
    omega
  let fact := facts.facts[offset]'offsetBound
  have factAt : facts.facts[offset]? = some fact := by simp only [fact,Array.getElem?_eq_getElem offsetBound]
  have header : source.start = 64*blockIndex := by
    have checked := Array.all_eq_true.mp InstanceCheck.block_layout blockIndex inside
    have sourceEqual := (Array.getElem?_eq_some_iff.mp sourceAt).2
    simp only [Array.getElem_zipIdx,Nat.zero_add,sourceEqual,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1
  have offsetSmall : offset < 64 := by
    have codeBound := (Array.getElem?_eq_some_iff.mp codeAt).1
    have sourceEqual := (Array.getElem?_eq_some_iff.mp sourceAt).2
    have codeSize := SourceLookup.block_size blockIndex inside
    rw [sourceEqual] at codeSize
    omega
  have position : index = 64*blockIndex+offset := by rw [←key,valid.key,header]
  have lookup : Abstract.atIndex index = fact := by
    unfold Abstract.atIndex
    rw [position]
    have divided : (64*blockIndex+offset)/64 = blockIndex := by omega
    have remainder : (64*blockIndex+offset)%64 = offset := by omega
    rw [divided,remainder,factsAt]
    simp only [Option.getD_some,factAt]
  refine ⟨row,instruction,key,actual,valid.effects,?_,valid.call,shape,rewrite,?_⟩
  · simpa only [key] using valid.successors
  · rw [lookup]
    exact row_checked blockIndex offset source facts row instruction fact inside sourceAt factsAt rowAt codeAt factAt

#print axioms exists_row
end SPromote.AbstractRows
