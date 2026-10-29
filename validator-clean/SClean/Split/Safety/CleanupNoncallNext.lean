import SClean.Split.Safety.CleanupControlShape

/-!
[inferred] The complete noncall rule chooses the actual source successor
and transports its selected PC, demand context and saved-return meanings.
-- @ref LLP 0002.003#34-producers — derive local control support for every noncall cleanup row.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal

theorem cleanup_noncall_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (instruction : Arm64.Instr)
    (actual : Position.source node.index = instruction) (kind : ControlRows.NonCall instruction)
    (targetRow : TargetDemand.Row) (nextDemand : List Nat) (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related node.row.live targetRow.live values environment run.a.frames source.machine target.machine)
    (demand : TargetDemand.rowCheck node.row nextDemand targetRow (targetOption node.index) = true)
    (accepted : Symbolic.branchCheck node.index instruction (targetOption node.index) values = true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    ∃ nextContext, (nextContext,nextIndex) ∈ node.row.successors ∧
      CleanupControl run nextContext nextIndex (Word.exec instruction source) (execOptional (targetOption node.index) target) := by
  cases kind with
  | branch offset =>
    have mapping := (cleanup_mapped_control node.index node.codeBound _ actual trivial).2
    rw [mapping]
    obtain ⟨member,ready⟩ := cleanup_branch_next run node source target control offset actual nextIndex nextBound nextPC
    exact ⟨node.context,member,ready⟩
  | condition condition offset =>
    have mapping := cleanup_mapped_control node.index node.codeBound _ actual trivial
    have targetEq := mapping.2
    change targetOption node.index = some (.branchCond condition (Position.displacement node.index offset)) at targetEq
    rw [targetEq] at demand accepted ⊢
    obtain ⟨member,ready⟩ := cleanup_condition_next run node source target control condition offset actual mapping.1 targetRow nextDemand values environment
      related demand accepted nextIndex nextBound nextPC
    exact ⟨node.context,member,ready⟩
  | returned =>
    have mapping := (cleanup_mapped_control node.index node.codeBound _ actual trivial).2
    rw [mapping]
    exact cleanup_return_next run node source target control actual nextIndex nextBound nextPC
  | test nonzero register bit offset =>
    have operand := control_operand_form node.index node.codeBound
    rw [actual] at operand
    have form : register.toNat < 31 ∧ register.toNat ≠ 30 := of_decide_eq_true operand
    have registerEq := SPromote.PrivateForm.register register form.1
    rw [registerEq] at actual accepted nextPC ⊢
    let physical : Fin 31 := ⟨register.toNat,form.1⟩
    have mapping := cleanup_mapped_control node.index node.codeBound _ actual trivial
    have targetEq := mapping.2
    change targetOption node.index = some (.testBranch nonzero (Recipe.reg physical) bit (Position.displacement node.index offset)) at targetEq
    rw [targetEq] at demand accepted ⊢
    obtain ⟨member,ready⟩ := cleanup_test_next run node source target control nonzero physical bit offset actual form.2 mapping.1
      targetRow nextDemand values environment related demand accepted nextIndex nextBound nextPC
    exact ⟨node.context,member,ready⟩
  | compare width nonzero register offset =>
    have operand := control_operand_form node.index node.codeBound
    rw [actual] at operand
    have form : register.toNat < 31 ∧ register.toNat ≠ 30 := of_decide_eq_true operand
    have registerEq := SPromote.PrivateForm.register register form.1
    rw [registerEq] at actual accepted nextPC ⊢
    let physical : Fin 31 := ⟨register.toNat,form.1⟩
    rcases cleanup_mapped_comparison node.index node.codeBound width nonzero (Recipe.reg physical) offset actual with deleted | retained | folded
    · rw [deleted.2] at accepted ⊢
      obtain ⟨member,ready⟩ := cleanup_removed_compare_next run node source target control width nonzero physical offset actual form.2 deleted.1
        values environment targetRow.live related accepted nextIndex nextBound nextPC
      exact ⟨node.context,member,ready⟩
    · rw [retained.2] at demand accepted ⊢
      obtain ⟨member,ready⟩ := cleanup_comparison_next run node source target control width nonzero physical offset actual form.2 retained.1
        targetRow nextDemand values environment related demand accepted nextIndex nextBound nextPC
      exact ⟨node.context,member,ready⟩
    · rw [folded.2] at accepted ⊢
      obtain ⟨member,ready⟩ := cleanup_unconditional_compare_next run node source target control width nonzero physical offset actual form.2 folded.1
        values environment targetRow.live related accepted nextIndex nextBound nextPC
      exact ⟨node.context,member,ready⟩

theorem cleanup_noncall_internal (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (source target : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (actual : Position.source (context.block.start+offset) = instruction) (kind : ControlRows.NonCall instruction)
    (values : Symbolic.Pair) (environment : Environment) (targetLive : List Nat)
    (related : JointRows.Related (sourceDemand context offset).live targetLive values environment run.a.frames source.machine target.machine)
    (accepted : Symbolic.branchCheck (context.block.start+offset) instruction (targetOption (context.block.start+offset)) values = true)
    (inside : offset+1 < context.block.source.size) :
    (Word.exec instruction source).machine.pc = source.machine.pc+4 := by
  have internal := cleanup_internal_fact context offset bound inside
  rw [actual] at internal
  cases kind with
  | branch _ | condition _ _ | test _ _ _ _ | returned => contradiction
  | compare width nonzero register displacement =>
    have deleted : Position.kept (context.block.start+offset) = false := by
      simpa only [Flow.internal,Bool.not_eq_true'] using internal
    have targetEq : targetOption (context.block.start+offset) = none := by
      simp only [targetOption,deleted,Bool.false_eq_true,↓reduceIte]
    rw [targetEq] at accepted
    have operand := control_operand_form (context.block.start+offset) (cleanup_instruction_bounds context offset bound)
    rw [actual] at operand
    have form : register.toNat < 31 ∧ register.toNat ≠ 30 := of_decide_eq_true operand
    have registerEq := SPromote.PrivateForm.register register form.1
    rw [registerEq] at actual accepted ⊢
    exact cleanup_removed_compare run (context.node offset bound) source target width nonzero ⟨register.toNat,form.1⟩ displacement actual form.2
      values environment targetLive related accepted

end SClean.Split.Safety
