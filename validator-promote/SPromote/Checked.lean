import SPromote.ContextChecks
import SPromote.ContextSound
import SPromote.LinkChecks
import SPromote.SourceChecks
import SPromote.RewriteChecks
import SPromote.AbstractChecks

/-!
[inferred] Finite certificate consumers expose semantic premises for an
arbitrary row. No row gets to assume its own certificate check or replace a
failed computation by an unverified native answer.
-- @ref LLP 0002.003#118-s4-the-route — use bounded kernel checks through generic row extraction.
-/
namespace SPromote.Checked
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure RowValid (position : Nat) (row : Context.Row) (instruction : Arm64.Instr) : Prop where
  context : row.context < Context.frames.size
  lower : (Context.frame row.context).entry ≤ row.index
  upper : row.index < (Context.frame row.context).stop
  position : (Context.frame row.context).first+row.index-(Context.frame row.context).entry = position
  source : instruction = Context.sourceInstruction row.index
  effects : Context.demandEffects row instruction = some ⟨row.uses,row.definitions⟩
  successors : row.successors = Context.successors row instruction
  placement : Context.placementCheck row = true
  edge : Context.edgeCheck row = true
  switch : Context.switchCheck row instruction = true
  rewrite : Context.rewriteFrame row instruction = true
  exit : Context.exitCheck row instruction = true
  names : (row.live++row.out++row.uses++row.definitions).all Context.validName = true
  privateForm : Context.privateForm instruction = true
  pool : Context.poolAddress row instruction = true
  constants : Context.constantsReset row instruction = true

theorem effects_beq (left right : Static.Effects) (same : (left == right) = true) : left = right := by
  cases left with
  | mk uses definitions =>
    cases right with
    | mk otherUses otherDefinitions =>
      change (uses == otherUses && definitions == otherDefinitions) = true at same
      simp only [Bool.and_eq_true,beq_iff_eq] at same
      cases same.1
      cases same.2
      rfl

theorem option_effects_beq (left right : Option Static.Effects) (same : (left == right) = true) : left = right := by
  cases left <;> cases right <;> simp only [BEq.beq] at same
  · rfl
  · contradiction
  · contradiction
  · exact congrArg some (effects_beq _ _ same)

theorem row_valid (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (checked : Context.rowCheck position row instruction = true) : RowValid position row instruction := by
  simp only [Context.rowCheck,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq,and_assoc] at checked
  rcases checked with ⟨a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p⟩
  exact ⟨a,b,c,d,e,option_effects_beq _ _ f,g,h,i,j,k,l,m,n,o,p⟩

theorem context_block (index : Nat) (inside : index < Context.blocks.size) :
    Context.blockCheck index = true := by
  have checked := Array.all_eq_true.mp ContextChecks.all_blocks_checked index (by simpa using inside)
  simpa only [Array.getElem_range] using checked

theorem context_block_sizes (index : Nat) (block : Context.Block)
    (inside : index < Context.blocks.size) (found : Context.blocks[index]? = some block) :
    block.rows.size = block.code.size := by
  have checked := context_block index inside
  unfold Context.blockCheck at checked
  rw [found] at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  exact checked.1.2

theorem block_row (block : Context.Block) (offset : Nat) (row : Context.Row)
    (instruction : Arm64.Instr)
    (checked : block.rows.zipIdx.all (fun (row,offset) =>
      match block.code[offset]? with
      | none => false
      | some instruction => Context.rowCheck (block.first+offset) row instruction) = true)
    (rowAt : block.rows[offset]? = some row) (codeAt : block.code[offset]? = some instruction) :
    RowValid (block.first+offset) row instruction := by
  obtain ⟨bound,equal⟩ := Array.getElem?_eq_some_iff.mp rowAt
  have checkedRow := Array.all_eq_true.mp checked offset (by simpa only [Array.size_zipIdx] using bound)
  simp only [Array.getElem_zipIdx,Nat.zero_add,equal,codeAt] at checkedRow
  exact row_valid _ _ _ checkedRow

theorem context_row (index offset : Nat) (block : Context.Block) (row : Context.Row)
    (instruction : Arm64.Instr) (inside : index < Context.blocks.size)
    (blockAt : Context.blocks[index]? = some block)
    (rowAt : block.rows[offset]? = some row) (codeAt : block.code[offset]? = some instruction) :
    RowValid (block.first+offset) row instruction := by
  apply block_row block offset row instruction _ rowAt codeAt
  have checked := context_block index inside
  unfold Context.blockCheck at checked
  rw [blockAt] at checked
  simp only [Bool.and_eq_true] at checked
  exact checked.2

theorem uses_live (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (valid : RowValid position row instruction) : ∀ q ∈ row.uses, q ∈ row.live :=
  (ContextSound.placement_valid row valid.placement).inputsLive

theorem carried_live (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (valid : RowValid position row instruction) :
    ∀ q ∈ row.out, q ∉ row.definitions → q ∈ row.live :=
  (ContextSound.placement_valid row valid.placement).carriedLive

theorem writes_safe (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (valid : RowValid position row instruction) :
    ∀ q ∈ row.definitions, Placement.WriteSafe (Context.plan row.context) q row.out :=
  (ContextSound.placement_valid row valid.placement).writesSafe

#print axioms row_valid
#print axioms context_row
end SPromote.Checked
