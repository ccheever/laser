import S6.LexSpans.NextLine
import S6.LexSpans.RefusalIncrementJoint
import Validator.Showcase.LexerCore.RootRecovery.FinishFacts

/-!
[inferred] Earlier refusals advance the actual State base and take the real IR
back edge, re-establishing the paid header and the source State schema.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired recovered-line back edge.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem recovery_advance_source_joint (scanned : ScannedReady a origin l state old depth code bad) (nonzero : code≠0)
    (small : state.nref+1<20) (ready : RecoveredReady a c state l.header.count depth l.next code bad)
    (source : LineSource a c scope l (refusalState state depth) l.header.count depth code bad)
    (todo : c.todo = .stmt advance::marker l.header.s.base a.n) :
    ∃ t, Path a c t ∧ NextLine a l.header.s.base t (putField scope "s" "base" (Val.nat .size l.next)) .normal ∧
      ScanLine.Prefix fullLayouts fullProgram [advanceSource] scope .normal (putField scope "s" "base" (Val.nat .size l.next)) := by
  have facts := scanned_arithmetic scanned
  have paid := RootSplit.Structural.stack_mono_paid ready.stack (Nat.le_of_lt facts.2.2.2.2.1) facts.2.2.2.2.2.1
  have nextIR : Inputs c [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
    intro nv member
    exact ready.reads nv (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp [commonEnv])
  let base := {c with todo := marker l.header.s.base a.n}
  obtain ⟨p,checked,effect,view,stack,sourceAdvance⟩ := advance_source_joint
    (source.view.with_todo (todo := base.todo)) paid facts.2.2.2.2.2.1 nextIR source.line.nextRead
  have startEq : {c with todo := .stmt advance::base.todo} = c := Split.restore_todo todo
  have advancePath : Path a c p := by
    simpa only [startEq] using RootSplit.Structural.path_of_checked checked (effect.weaken (allowed := rootWrites a) (fun _ no => no.elim))
  have pTodo : p.todo = marker l.header.s.base a.n := by cases checked.segment <;> assumption
  let final := {p with todo := headTasks (some [a.n-l.header.s.base])}
  have nextStep : step lexerS3 p = .next final := by
    have rule := step_loopNext (prep := RootSplit.prep) (cond := RootSplit.condition) (ann := RootSplit.annotation) (body := RootSplit.body)
      (rank := [a.n-l.header.s.base]) lexerS3 {p with todo := outerRest}
    have pending : p.todo = .loopNext RootSplit.prep RootSplit.condition RootSplit.annotation RootSplit.body [a.n-l.header.s.base]::outerRest := pTodo
    simpa only [final,headTasks,Split.restore_todo pending] using rule
  have back : Path a p final := Split.Path.todoStep a view.ir.2.1 nextStep
  have finalView : RootView a final (putField scope "s" "base" (Val.nat .size l.next)) (recovered l state depth) l.header.count := view.with_todo
  obtain ⟨rootInv,reserve⟩ := recovered_root_invariant scanned nonzero small finalView.ir stack
  let head : Head := ⟨final,recovered l state depth,l.header.count,some [a.n-l.header.s.base]⟩
  have constants : Inputs final [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact finalView.ir.2.2.2.2.1 _ (by simp)
    · exact finalView.ir.2.2.2.2.1 _ (by simp)
    · exact finalView.irConsumed _ (by simp)
  have progressed : l.header.s.base<l.next := by have := scanned.2.2.2.2.1; omega
  have inv : HeaderInv a head := ⟨rootInv,reserve,finalView.ir.2.1,finalView.ir.2.2.1,constants,rfl,
    Or.inr ⟨a.n-l.header.s.base,rfl,by have := facts.2.2.2.2.2.1; change a.n-l.next<a.n-l.header.s.base; omega⟩⟩
  exact ⟨final,advancePath.trans back,next_line_header (finalView.header inv) finalView.schema progressed (Or.inl rfl) rfl,sourceAdvance⟩

#print axioms recovery_advance_source_joint
end S6.LexSpans
