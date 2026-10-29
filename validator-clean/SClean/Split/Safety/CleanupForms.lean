import SClean.Split.Safety.CleanupRowFacts

/-!
[inferred] The ordinary value rule consumes source and target form facts
from the same actual row coordinate, including saved-link slot membership.
-- @ref LLP 0002.003#34-producers — discharge semantic form premises from frozen row checks.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
  Position.source Position.target Position.point Position.kept

theorem cleanup_instruction_bounds (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    context.block.start+offset < 8985 :=
  (BlockShapeSound.in_code context.block (cleanup_block_shape context) (cleanup_block_flow context) offset bound).2.2

theorem cleanup_link_form (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    Links.forms (context.block.start+offset) = true := by
  have bounds := BlockShapeSound.in_code context.block (cleanup_block_shape context) (cleanup_block_flow context) offset bound
  exact LinkRows.forms context.block.context (context.block.start+offset) (cleanup_block_flow context).context bounds.1 bounds.2.1

theorem cleanup_pure_forms (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    PureForms.check context.block.source[offset] = true ∧
      ∀ candidate ∈ (context.block.target[offset]?.getD none).toList, PureForms.check candidate = true := by
  have within := cleanup_instruction_bounds context offset bound
  have actual := cleanup_row context offset bound
  constructor
  · rw [actual.1]
    exact InstructionRows.source_form _ within
  · rw [actual.2]
    intro candidate member
    unfold targetOption at member
    split at member
    · rename_i kept
      simp only [Option.toList_some,List.mem_singleton] at member
      subst candidate
      exact InstructionRows.target_form _ within kept
    · contradiction

theorem cleanup_link_slots (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size) :
    (∀ load address, context.block.source[offset] = .memory load .x 30 6 (.offset address) → address.toNat ∈ Links.proposal.links) ∧
      (∀ candidate ∈ (context.block.target[offset]?.getD none).toList, ∀ load address,
        candidate = .memory load .x 30 6 (.offset address) → address.toNat ∈ Links.proposal.links) := by
  have form := cleanup_link_form context offset bound
  have actual := cleanup_row context offset bound
  constructor
  · intro load address instruction
    exact (LinkForms.source _ load address (actual.1.symm.trans instruction) form).2.2
  · rw [actual.2]
    intro candidate member load address instruction
    unfold targetOption at member
    split at member
    · rename_i kept
      simp only [Option.toList_some,List.mem_singleton] at member
      exact TargetLinkForms.target _ load address kept (member.symm.trans instruction) form
    · contradiction

end SClean.Split.Safety
