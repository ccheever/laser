import SClean.Split.Safety.CleanupAdrRow
import SClean.Split.Safety.CleanupControlShape

/-!
[inferred] The exact accepted ADR row names both relocated pool addresses.
The physical destination is independently checked against the source image.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — obtain actual pool pointer formation from the checked reached row.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem cleanup_symbolic_adr (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (destination : Arm64.Reg) (sourceOffset : Addr)
    (actual : Position.source (context.block.start+offset) = .adr false destination sourceOffset)
    (checked : Symbolic.step (context.block.start+offset) (sourceDemand context offset).out (.adr false destination sourceOffset)
      (targetOption (context.block.start+offset)) (Tables.interpret before) = some result)
    (afterEq : after = Tables.reify (Tables.keys context.block) result)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  have operand := control_operand_form index (cleanup_instruction_bounds context offset bound)
  change controlOperandForm (Position.source (context.block.start+offset)) = true at operand
  rw [actual] at operand
  have destinationEq : destination = 1 := of_decide_eq_true operand
  subst destination
  have targetEq := (cleanup_mapped_control index (cleanup_instruction_bounds context offset bound) _ actual trivial).2
  change targetOption index = some (.adr false 1 (Position.displacement index sourceOffset)) at targetEq
  unfold Symbolic.step at checked
  dsimp only at checked
  change targetOption (context.block.start+offset) = some (.adr false 1 (Position.displacement index sourceOffset)) at targetEq
  rw [targetEq] at checked
  dsimp only at checked
  split at checked
  next sourceAddress =>
    split at checked
    next targetAddress =>
      have resultEq := (Option.some.inj checked).symm
      rw [resultEq] at afterEq
      exact cleanup_adr_row run context offset bound before after source target heap control environment related bases sourceOffset
        (Position.displacement index sourceOffset) actual targetEq sourceAddress.1 targetAddress.2 afterEq sourceSafe
    next rejected => contradiction
  next rejected => contradiction

end SClean.Split.Safety
