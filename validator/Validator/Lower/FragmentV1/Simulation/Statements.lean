import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.StatementComposition
import Validator.Lower.FragmentV1.LoopSource
import Validator.Lower.FragmentV1.Erasure
import Validator.Lower.FragmentV1.Simulation.Statements.Sequence
import Validator.Lower.FragmentV1.Simulation.Statements.Entries
import Validator.Lower.FragmentV1.Simulation.Statements.LoopHead
import Validator.Lower.FragmentV1.Simulation.Statements.LoopNext
import Validator.Lower.FragmentV1.Simulation.Statements.InitialExpression
import Validator.Lower.FragmentV1.Simulation.Statements.TestExpressions
import Validator.Lower.FragmentV1.Simulation.Statements.Branch
import Validator.Lower.FragmentV1.Simulation.Statements.LoopBody
import Validator.Lower.FragmentV1.Simulation.Statements.Unsupported
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import Validator.Lower.FragmentV1.Simulation.Statements.MemorySource
import Validator.Lower.FragmentV1.Simulation.Statements.Memory
import Validator.Lower.FragmentV1.Simulation.Statements.SourceRelation
import Validator.Lower.FragmentV1.Simulation.Statements.ErasedSource

/-!
[inferred] This lane derives certificate slices, memory obligations and
structured control transitions. The dispatch below proves structural entry,
loop backedges, conditional choices and true loop tests. Its final remainder
is still open; the helper modules contain no admissions.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain nearest break/continue, prep and return timing.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem statement_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    StatementSteps p image := by
  intro a ir next s related nonFrame sourceStep safe
  by_cases isSeq : ∃ first second rest, ir.todo = .stmt (.seq first second)::rest
  · obtain ⟨first, second, rest, todo⟩ := isSeq
    have same : {ir with todo := .stmt (.seq first second)::rest} = ir := by
      cases ir
      simp_all
    have source := Erased.seq_step p ir rest first second
    rw [same] at source
    have target : next = {ir with todo := .stmt first :: .stmt second :: rest} :=
      Transition.next.inj (sourceStep.symm.trans source)
    rw [target]
    exact Statements.seq_entry h related first second rest todo
  · by_cases isIte : ∃ prep condition yes no rest, ir.todo = .stmt (.ite prep condition yes no)::rest
    · obtain ⟨prep, condition, yes, no, rest, todo⟩ := isIte
      have same : {ir with todo := .stmt (.ite prep condition yes no)::rest} = ir := by
        cases ir
        simp_all
      have source := Erased.ite_step p ir rest prep condition yes no
      rw [same] at source
      have target : next = {ir with todo := .stmt prep :: .branch condition yes no :: rest} :=
        Transition.next.inj (sourceStep.symm.trans source)
      rw [target]
      exact Statements.ite_entry h related prep yes no condition rest todo
    · by_cases isWhile : ∃ prep condition ann body rest, ir.todo = .stmt (.while prep condition ann body)::rest
      · obtain ⟨prep, condition, ann, body, rest, todo⟩ := isWhile
        have same : {ir with todo := .stmt (.while prep condition ann body)::rest} = ir := by
          cases ir
          simp_all
        have source := Erased.while_step p ir rest prep condition ann body
        rw [same] at source
        have target : next = {ir with todo := .loopHead prep condition ann body none :: rest} :=
          Transition.next.inj (sourceStep.symm.trans source)
        rw [target]
        exact Statements.while_entry h related prep body condition ann rest todo
      · by_cases isHead : ∃ prep condition ann body previous rest,
            ir.todo = .loopHead prep condition ann body previous::rest
        · obtain ⟨prep, condition, ann, body, previous, rest, todo⟩ := isHead
          have same : {ir with todo := .loopHead prep condition ann body previous::rest} = ir := by
            cases ir
            simp_all
          have source := sourceStep
          rw [← same] at source
          obtain ⟨_, target⟩ := Statements.loop_head_source p ir next rest prep body condition ann previous source
          rw [target]
          exact Statements.loop_head_entry h related prep body condition ann previous rest todo
        · by_cases isNext : ∃ prep condition ann body rank rest,
              ir.todo = .loopNext prep condition ann body rank::rest
          · obtain ⟨prep, condition, ann, body, rank, rest, todo⟩ := isNext
            have same : {ir with todo := .loopNext prep condition ann body rank::rest} = ir := by
              cases ir
              simp_all
            have source := Statement.loop_next_step p {ir with todo := rest} prep body condition ann rank
            change step p {ir with todo := .loopNext prep condition ann body rank::rest} = _ at source
            rw [same] at source
            have target : next = {ir with todo := .loopHead prep condition ann body (some rank)::rest} :=
              Transition.next.inj (sourceStep.symm.trans source)
            rw [target]
            exact Statements.loop_next_entry h related prep body condition ann rank rest todo
          · by_cases isLane : ∃ stmt rest, Statements.LaneStatement stmt ∧ ir.todo = .stmt stmt::rest
            · obtain ⟨stmt, rest, lane, todo⟩ := isLane
              exact False.elim (Statements.lane_statement_impossible h related lane rest todo)
            · by_cases isBranch : ∃ condition yes no rest, ir.todo = .branch condition yes no::rest
              · obtain ⟨condition, yes, no, rest, todo⟩ := isBranch
                have same : {ir with todo := .branch condition yes no::rest} = ir := by
                  cases ir
                  simp_all
                have source := sourceStep
                rw [← same] at source
                obtain ⟨value, evaluated, target⟩ := Statements.branch_source p ir next rest condition yes no source
                rw [target]
                exact Statements.branch_entry h expressions related condition yes no rest todo value evaluated
              · by_cases isTrueTest : ∃ prep condition ann body previous rest,
                    ir.todo = .loopTest prep condition ann body previous::rest ∧
                    evalBool ir.frame ir.state condition = .ok true
                · obtain ⟨prep, condition, ann, body, previous, rest, todo, evaluated⟩ := isTrueTest
                  have same : {ir with todo := .loopTest prep condition ann body previous::rest} = ir := by
                    cases ir
                    simp_all
                  have source := sourceStep
                  rw [← same] at source
                  rcases Statements.loop_test_source p ir next rest prep body condition ann previous source with
                    ⟨isFalse, _⟩ | ⟨_, rank, target⟩
                  · cases Except.ok.inj (isFalse.symm.trans evaluated)
                  · rw [target]
                    exact Statements.loop_body_entry h expressions related prep body condition ann previous rank rest todo evaluated
                · -- Remaining: scalar writes, loads/stores, erased fallthrough,
                  -- false loop-test destinations and break/continue exits.
                  sorry

#print axioms statement_steps
end Validator.Lower.FragmentV1.Simulation
