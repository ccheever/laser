import Validator.Lower.FragmentV1.Simulation.Statements.LoopExit.Resume
import Validator.Lower.FragmentV1.Simulation.Statements.LoopExit.FalseTest
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[inferred] Keep the two source timings explicit: break completion consumes
its successful invariant check, while false tests use only false evaluation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve the distinct source obligations of the two loop exits.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.LoopExit
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem break_done_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .loopBreak ann::rest) (stepped : step p ir = .next next) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
  have same : {ir with todo := .loopBreak ann::rest} = ir := by cases ir; simp_all
  have source := stepped
  rw [← same] at source
  obtain ⟨_, target⟩ := loop_break_source p ir next rest ann source
  rw [target]
  exact break_resume h related ann rest todo

theorem false_test_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task)
    (todo : ir.todo = .loopTest prep condition ann body previous::rest)
    (evaluated : evalBool ir.frame ir.state condition = .ok false)
    (stepped : step p ir = .next next) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
  have same : {ir with todo := .loopTest prep condition ann body previous::rest} = ir := by
    cases ir; simp_all
  have source := stepped
  rw [← same] at source
  have target : next = {ir with todo := rest} := by
    rcases loop_test_source p ir next rest prep body condition ann previous source with
      ⟨_, target⟩ | ⟨trueTest, _⟩
    · exact target
    · rw [evaluated] at trueTest
      cases trueTest
  obtain ⟨u, tested, intermediate⟩ := false_test_branch h expressions related prep body condition ann previous rest todo evaluated
  obtain ⟨t, resumed, final⟩ := break_resume h intermediate ann rest rfl
  exact ⟨t, tested.trans resumed, by simpa only [target] using final⟩

#print axioms break_done_step
#print axioms false_test_step
end Validator.Lower.FragmentV1.Simulation.Statements.LoopExit
