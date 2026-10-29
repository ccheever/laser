import S6.LexSpans.EofJoint

/-!
[inferred] Post-loop debt supplies exactly the count credits used by EOF. The
conditional executes at the actual frozen IR task and actual source Scope.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired root exit-to-return boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem eof_source_joint (helpers : Joint.HelpersReady) (info : ExitInfo a c state count consumed)
    (view : OutputView a c scope state count consumed) :
    ∃ t after final, Path a c t ∧ OutputView a t final after count consumed ∧ t.todo=[.stmt returnSetup] ∧
      ScanLine.Prefix fullLayouts fullProgram [S6.LexSpans.eof] scope .normal final := by
  have credit : Credit a state.ntok count := by
    have lower := info.stack.1
    rcases info.budget.2.2.2 with ⟨bound,capacity⟩
    change state.ntok+((count-1)+pendingNewline {state with base:=consumed}+2*(a.n-consumed)+1)≤2*a.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : Eof.Ready a c state count consumed count := ⟨view.ir,info.stack,info.consumedRead,credit⟩
  let base := {c with todo := [.stmt returnSetup]}
  obtain ⟨t,after,final,checked,_,_,effect,afterView,sourceEOF⟩ := eof_conditional_source_joint helpers
    (ready.todo base.todo) (view.with_todo (todo := base.todo)) info.line (fun small => (info.complete small).2)
  have path : Path a c t := by
    have start : {c with todo := .stmt RootSplit.eof::base.todo}=c := Split.restore_todo info.todo
    simpa only [start] using Eof.checked_path checked effect
  have pending : t.todo=[.stmt returnSetup] := by cases checked.segment <;> assumption
  exact ⟨t,after,final,path,afterView,pending,sourceEOF⟩

#print axioms eof_source_joint
end S6.LexSpans
