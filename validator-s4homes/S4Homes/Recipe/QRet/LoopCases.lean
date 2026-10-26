import S4Homes.Recipe.QRet.LoopFalseTest
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[observed] Reuse S3's source inversion and retain distinct false-test and
successful break-invariant timing. Both paths use configured control slices.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve both loop-exit source timings.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1
open Simulation.Statements (loop_break_source loop_test_source)
set_option backward.isDefEq.respectTransparency false

theorem break_done_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .loopBreak ann::rest) (stepped : step p ir = .next next) :
    ∃ t, Word.Segment image s t ∧ S4Homes.StateRel p image a next t := by
  have same : {ir with todo := .loopBreak ann::rest} = ir := by cases ir; simp_all
  have source := stepped
  rw [← same] at source
  obtain ⟨_, target⟩ := loop_break_source p ir next rest ann source
  rw [target]
  exact break_resume h related ann rest todo

theorem false_test_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) (expressions : QRet.ExpressionCorrect p image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task)
    (todo : ir.todo = .loopTest prep condition ann body previous::rest)
    (evaluated : evalBool ir.frame ir.state condition = .ok false)
    (stepped : step p ir = .next next) :
    ∃ t, Word.Segment image s t ∧ S4Homes.StateRel p image a next t := by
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


#print axioms false_test_step
#print axioms break_done_step
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
