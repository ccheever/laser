import SPromote.FormsChecks
import SPromote.SourceRows

/-!
[inferred] Every actual source instruction satisfies the checked dispatcher
form, so no unsupported instruction is silently omitted by simulation cases.
-- @ref LLP 0002.003#118-s4-the-route — connect form checks to the complete source image.
-/
namespace SPromote.FormsSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem block_checked (index : Nat) (inside : index < Static.blocks.size) (block : Static.Block)
    (found : Static.blocks[index]? = some block) : block.code.all Forms.check = true := by
  have check := Array.all_eq_true.mp FormsChecks.all_blocks_checked index (by simpa only [Array.size_range] using inside)
  simp only [Array.getElem_range] at check
  unfold Forms.blockCheck at check
  rw [found] at check
  exact check

theorem checked (index : Nat) (bound : index < 8967) : Forms.check (Context.sourceInstruction index) = true := by
  obtain ⟨blockIndex,offset,block,row,instruction,inside,found,rowAt,codeAt,key,actual,valid,shape,rewrite⟩ :=
    SourceRows.exists_row index bound
  have checked := block_checked blockIndex inside block found
  obtain ⟨offsetBound,equal⟩ := Array.getElem?_eq_some_iff.mp codeAt
  rw [actual]
  exact equal ▸ Array.all_eq_true.mp checked offset offsetBound

theorem alignment (instruction : Arm64.Instr) (check : Forms.check instruction = true) :
    ∀ offset, (∃ link, instruction = .branch link offset) ∨
      (∃ condition, instruction = .branchCond condition offset) ∨
      (∃ width nonzero register, instruction = .compareBranch width nonzero register offset) ∨
      (∃ nonzero register bit, instruction = .testBranch nonzero register bit offset) → offset.toNat%4 = 0 := by
  intro offset shape
  rcases shape with ⟨link,rfl⟩ | ⟨condition,rfl⟩ | ⟨width,nonzero,register,rfl⟩ | ⟨nonzero,register,bit,rfl⟩ <;>
    exact of_decide_eq_true check

#print axioms checked
end SPromote.FormsSound
