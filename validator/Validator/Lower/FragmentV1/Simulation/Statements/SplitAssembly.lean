import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.StatementComposition
import Validator.Lower.FragmentV1.LoopSource
import Validator.Lower.FragmentV1.Erasure
import Validator.Lower.FragmentV1.Simulation.Statements.Sequence
import Validator.Lower.FragmentV1.Simulation.Statements.Entries
import Validator.Lower.FragmentV1.Simulation.Statements.LoopHead
import Validator.Lower.FragmentV1.Simulation.Statements.LoopNext
import Validator.Lower.FragmentV1.Simulation.Statements.Branch
import Validator.Lower.FragmentV1.Simulation.Statements.LoopBody
import Validator.Lower.FragmentV1.Simulation.Statements.Unsupported
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[inferred] Exhaustive small-step assembly, parameterized by the four open
contracts. Completed structural and branch cases use their proved helpers
directly. This module imports none of the four unfinished implementations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — cover every non-frame transition without a whole-statement oracle.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

theorem statement_steps_of_cases {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (data : DataSteps p image) (fallthrough : FallthroughSteps p image)
    (loopExit : LoopExitSteps p image) (jumps : JumpSteps p image) :
    StatementSteps p image := by
  intro a ir next s related nonFrame sourceStep safe
  cases todo : ir.todo with
  | nil => exact False.elim (nonFrame (by simp only [FrameTransfer, todo]))
  | cons task rest =>
    have same : {ir with todo := task::rest} = ir := by
      cases ir
      simp_all
    cases task with
    | stmt statement =>
      cases statement with
      | skip =>
        exact fallthrough a ir next s related nonFrame ⟨.skip, rest, .skip, todo⟩ sourceStep safe
      | assign destination value =>
        exact data a ir next s related nonFrame
          ⟨_, rest, .assign destination value, todo⟩ sourceStep safe
      | seq first second =>
        have source := Erased.seq_step p ir rest first second
        rw [same] at source
        have target : next = {ir with todo := .stmt first :: .stmt second :: rest} :=
          Transition.next.inj (sourceStep.symm.trans source)
        rw [target]
        exact seq_entry h related first second rest todo
      | guard condition site code =>
        exact fallthrough a ir next s related nonFrame
          ⟨_, rest, .guard condition site code, todo⟩ sourceStep safe
      | fact fact =>
        exact fallthrough a ir next s related nonFrame ⟨_, rest, .fact fact, todo⟩ sourceStep safe
      | invariant clause =>
        exact fallthrough a ir next s related nonFrame
          ⟨_, rest, .invariant clause, todo⟩ sourceStep safe
      | checkAccess buffer index fields write check =>
        exact fallthrough a ir next s related nonFrame
          ⟨_, rest, .checkAccess buffer index fields write check, todo⟩ sourceStep safe
      | loadLane destination buffer offset check =>
        exact False.elim (lane_statement_impossible h related
          (.load destination buffer offset check) rest todo)
      | storeLane buffer offset value check =>
        exact False.elim (lane_statement_impossible h related
          (.store buffer offset value check) rest todo)
      | load destination buffer index field check =>
        exact data a ir next s related nonFrame
          ⟨_, rest, .load destination buffer index field check, todo⟩ sourceStep safe
      | store buffer index field value check =>
        exact data a ir next s related nonFrame
          ⟨_, rest, .store buffer index field value check, todo⟩ sourceStep safe
      | ite prep condition yes no =>
        have source := Erased.ite_step p ir rest prep condition yes no
        rw [same] at source
        have target : next = {ir with todo := .stmt prep :: .branch condition yes no :: rest} :=
          Transition.next.inj (sourceStep.symm.trans source)
        rw [target]
        exact ite_entry h related prep yes no condition rest todo
      | «while» prep condition ann body =>
        have source := Erased.while_step p ir rest prep condition ann body
        rw [same] at source
        have target : next = {ir with todo := .loopHead prep condition ann body none :: rest} :=
          Transition.next.inj (sourceStep.symm.trans source)
        rw [target]
        exact while_entry h related prep body condition ann rest todo
      | call destinations function arguments site =>
        exact False.elim (nonFrame (by simp only [FrameTransfer, todo]))
      | ret values =>
        exact False.elim (nonFrame (by simp only [FrameTransfer, todo]))
      | breakLoop =>
        exact jumps a ir next s related nonFrame ⟨_, rest, .breakLoop, todo⟩ sourceStep safe
      | continueLoop =>
        exact jumps a ir next s related nonFrame ⟨_, rest, .continueLoop, todo⟩ sourceStep safe
    | branch condition yes no =>
      have source := sourceStep
      rw [← same] at source
      obtain ⟨value, evaluated, target⟩ := branch_source p ir next rest condition yes no source
      rw [target]
      exact branch_entry h expressions related condition yes no rest todo value evaluated
    | loopHead prep condition ann body previous =>
      have source := sourceStep
      rw [← same] at source
      obtain ⟨_, target⟩ := loop_head_source p ir next rest prep body condition ann previous source
      rw [target]
      exact loop_head_entry h related prep body condition ann previous rest todo
    | loopTest prep condition ann body previous =>
      have source := sourceStep
      rw [← same] at source
      rcases loop_test_source p ir next rest prep body condition ann previous source with
        ⟨evaluated, _⟩ | ⟨evaluated, rank, target⟩
      · exact loopExit a ir next s related nonFrame
          (.falseTest prep condition ann body previous rest todo evaluated) sourceStep safe
      · rw [target]
        exact loop_body_entry h expressions related prep body condition ann previous rank rest todo evaluated
    | loopBreak ann =>
      exact loopExit a ir next s related nonFrame (.breakDone ann rest todo) sourceStep safe
    | loopNext prep condition ann body rank =>
      have source := Statement.loop_next_step p {ir with todo := rest} prep body condition ann rank
      change step p {ir with todo := .loopNext prep condition ann body rank::rest} = _ at source
      rw [same] at source
      have target : next = {ir with todo := .loopHead prep condition ann body (some rank)::rest} :=
        Transition.next.inj (sourceStep.symm.trans source)
      rw [target]
      exact loop_next_entry h related prep body condition ann rank rest todo

#print axioms statement_steps_of_cases
end Validator.Lower.FragmentV1.Simulation.Statements
