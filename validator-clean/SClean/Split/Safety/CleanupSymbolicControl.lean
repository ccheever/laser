import SClean.Split.Safety.CleanupNoncallComplete
import SClean.Split.Safety.CleanupCallRow

/-!
[inferred] Exact symbolic execution supplies the checked branch predicate
and the corresponding carried or fresh-LR output table.
-- @ref LLP 0002.003#34-producers — decode the actual symbolic control row before applying semantic branch rules.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem symbolic_noncall_step (index : Nat) (after : List Nat) (instruction : Arm64.Instr)
    (kind : ControlRows.NonCall instruction) (target : Option Arm64.Instr) (before result : Symbolic.Pair)
    (checked : Symbolic.step index after instruction target before = some result) :
    Symbolic.branchCheck index instruction target before = true ∧ result = before := by
  cases kind
  all_goals
    change (if Symbolic.branchCheck index _ target before then some before else none) = some result at checked
    split at checked
    next accepted => exact ⟨accepted,(Option.some.inj checked).symm⟩
    next rejected => contradiction

theorem cleanup_control_dispatch (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (instruction : Arm64.Instr) (actual : Position.source (context.block.start+offset) = instruction) (kind : ControlRows.NonCall instruction)
    (checked : Symbolic.step (context.block.start+offset) (sourceDemand context offset).out instruction
      (targetOption (context.block.start+offset)) (Tables.interpret before) = some result)
    (afterEq : after = Tables.reify (Tables.keys context.block) result) :
    CleanupRowResult run context offset after source target := by
  obtain ⟨accepted,resultEq⟩ := symbolic_noncall_step _ _ instruction kind _ _ result checked
  rw [resultEq] at afterEq
  exact cleanup_noncall_complete run context offset bound before after source target heap control environment related bases instruction actual kind accepted afterEq

theorem cleanup_symbolic_call (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (stable : StepStability.Pair (context.block.start+offset) (Tables.interpret before)) (sourceOffset : Addr)
    (actual : Position.source (context.block.start+offset) = .branch true sourceOffset)
    (checked : Symbolic.step (context.block.start+offset) (sourceDemand context offset).out (.branch true sourceOffset)
      (targetOption (context.block.start+offset)) (Tables.interpret before) = some result)
    (afterEq : after = Tables.reify (Tables.keys context.block) result) :
    CleanupRowResult run context offset after source target := by
  change (if Symbolic.branchCheck (context.block.start+offset) (.branch true sourceOffset)
      (targetOption (context.block.start+offset)) (Tables.interpret before) then
    some ⟨Symbolic.update (Tables.interpret before).source 30 (Symbolic.atom 8 (context.block.start+offset) 0),
      Symbolic.update (Tables.interpret before).target 30 (Symbolic.atom 9 (context.block.start+offset) 0)⟩ else none) = some result at checked
  split at checked
  next accepted =>
    have resultEq := (Option.some.inj checked).symm
    rw [resultEq] at afterEq
    exact cleanup_call_row run context offset bound before after source target heap control environment related bases stable sourceOffset actual afterEq
  next rejected => contradiction

end SClean.Split.Safety
