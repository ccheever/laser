import SPromote.Checked
import SPromote.SourceLookup

/-!
[inferred] Reuse the original typed instruction summaries to justify constant
flow and reserved-register framing. Context demand sets are deliberately
smaller; they cannot replace these full semantic read/write summaries.
-- @ref LLP 0002.003#118-s4-the-route — bind full source effects and target rewrite checks to arbitrary source rows.
-/
namespace SPromote.RawChecked
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

structure RowValid (block : Static.Block) (offset : Nat) (row : Static.Row) (instruction : Arm64.Instr) : Prop where
  key : row.index = block.start+offset
  effects : Static.effects instruction = some ⟨row.uses,row.definitions⟩
  call : row.call = Static.isCall instruction
  successors : row.successors = Static.successorIndices row.index instruction
  live : Static.rowLive row = true

theorem block_checked (index : Nat) (block : Static.Block)
    (inside : index < Static.blocks.size) (found : Static.blocks[index]? = some block) : Static.blockCheck block = true := by
  have checked := Array.all_eq_true.mp BatchChecks.all_blocks_checked index inside
  have same := (Array.getElem?_eq_some_iff.mp found).2
  simpa only [same] using checked

theorem row_valid (block : Static.Block) (offset : Nat) (row : Static.Row) (instruction : Arm64.Instr)
    (checked : Static.blockCheck block = true)
    (rowAt : block.rows[offset]? = some row) (codeAt : block.code[offset]? = some instruction) :
    RowValid block offset row instruction := by
  simp only [Static.blockCheck,Bool.and_eq_true] at checked
  obtain ⟨rowBound,rowEqual⟩ := Array.getElem?_eq_some_iff.mp rowAt
  have member := Array.all_eq_true.mp checked.2 offset (by simpa only [Array.size_zipIdx] using rowBound)
  simp only [Array.getElem_zipIdx,Nat.zero_add,rowEqual,Bool.and_eq_true,beq_iff_eq] at member
  have key := member.1.1
  have shape := member.1.2
  have live := member.2
  have difference : row.index-block.start = offset := by omega
  unfold Static.rowShapeIn at shape
  rw [difference,codeAt] at shape
  simp only [Option.getD_some] at shape
  cases effects : Static.effects instruction with
  | none => simp only [effects,Bool.false_eq_true] at shape
  | some summary =>
    simp only [effects,Bool.and_eq_true,beq_iff_eq] at shape
    have uses := shape.1.1.1
    have definitions := shape.1.1.2
    have summaryEq : summary = ⟨row.uses,row.definitions⟩ := by
      cases summary
      simp_all
    exact ⟨key,by rw [effects,summaryEq],shape.1.2,shape.2,live⟩

theorem source_shape (index : Nat) (block : Static.Block) (offset : Nat) (row : Static.Row)
    (instruction : Arm64.Instr) (inside : index < Static.blocks.size)
    (found : Static.blocks[index]? = some block)
    (rowAt : block.rows[offset]? = some row) (codeAt : block.code[offset]? = some instruction) :
    SourceShape.rowCheck row instruction = true := by
  have checked := Array.all_eq_true.mp SourceChecks.all_blocks_checked index (by simpa only [Array.size_range] using inside)
  simp only [Array.getElem_range] at checked
  unfold SourceShape.blockCheck at checked
  rw [found] at checked
  obtain ⟨rowBound,rowEqual⟩ := Array.getElem?_eq_some_iff.mp rowAt
  have member := Array.all_eq_true.mp checked offset (by simpa only [Array.size_zipIdx] using rowBound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,rowEqual,codeAt] using member

theorem rewrite (index : Nat) (block : Static.Block) (offset : Nat) (row : Static.Row)
    (instruction : Arm64.Instr) (inside : index < Static.blocks.size)
    (found : Static.blocks[index]? = some block)
    (rowAt : block.rows[offset]? = some row) (codeAt : block.code[offset]? = some instruction) :
    TargetCheck.rowCheck row instruction = true := by
  have checked := Array.all_eq_true.mp RewriteChecks.all_blocks_checked index (by simpa only [Array.size_range] using inside)
  simp only [Array.getElem_range] at checked
  unfold TargetCheck.blockCheck at checked
  rw [found] at checked
  obtain ⟨rowBound,rowEqual⟩ := Array.getElem?_eq_some_iff.mp rowAt
  have member := Array.all_eq_true.mp checked offset (by simpa only [Array.size_zipIdx] using rowBound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,rowEqual,codeAt] using member

#print axioms row_valid
#print axioms source_shape
#print axioms rewrite
end SPromote.RawChecked
