/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedLoopLoopCases.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedLoopLoopFalseTest
import S4Homes.Recipe.QRet.LoopCases

/-!
[inferred] Strengthen the existing loop-exit proof with public scope, using
scoped expressions and PC-only corridors with unchanged syntax evidence.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through false tests and loop completion.
-/
namespace SClean.Split.Values.Source.ScopedLoop
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.LoopProof
open FragmentV1Alloc S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.Encode (Item Label)
open Simulation.Statements (point_eq_head function_lookup loop_test_parent function_at_node source_subtree evalBool_eval relative_target loop_break_source loop_test_source)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem break_done_step (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : S4Homes.Recipe.QRet.Static p candidate image) {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .loopBreak ann::rest) (stepped : step p ir = .next next) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a next t := by
  have same : {ir with todo := .loopBreak ann::rest} = ir := by cases ir; simp_all
  have source := stepped
  rw [← same] at source
  obtain ⟨_, target⟩ := loop_break_source p ir next rest ann source
  rw [target]
  exact break_resume scopeFrame codeBase h related ann rest todo

theorem false_test_step (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : S4Homes.Recipe.QRet.Static p candidate image) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task)
    (todo : ir.todo = .loopTest prep condition ann body previous::rest)
    (evaluated : evalBool ir.frame ir.state condition = .ok false)
    (stepped : step p ir = .next next) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a next t := by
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
  obtain ⟨u, tested, intermediate⟩ := false_test_branch scopeFrame codeBase h expressions related prep body condition ann previous rest todo evaluated
  obtain ⟨t, resumed, final⟩ := break_resume scopeFrame codeBase h intermediate ann rest rfl
  exact ⟨t, PublicSegments.trans tested resumed, by simpa only [target] using final⟩


end SClean.Split.Values.Source.ScopedLoop
