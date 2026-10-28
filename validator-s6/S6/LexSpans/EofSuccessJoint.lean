import S6.LexSpans.EofLoopJoint
import S6.LexSpans.EofLastJoint
import S6.LexSpans.EofRaise
import S6.LexSpans.StateUpdate

/-!
[inferred] The source EOF success arm raises line, emits outstanding dedents,
then emits EOF at its actual State scope with the reserved final credit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired EOF success body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Eof
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def eofSuccessSource : List Surface.Stmt := [.addAssign (.field "s" "line") (.num .u32 1),
  .forRange "j" (.num .size 1) (.var "count") [eofEmitSource 8],eofEmitSource 9]

theorem eof_success_source_joint (helpers : Joint.HelpersReady) (ready : Ready a c s count a.n count)
    (view : RootView a c scope s count)
    (line : s.line ≤ a.n) (enabled : s.nref = 0) :
    ∃ t next final, Hoare.CoreRules.Checked lexerS3 a success c .normal [] t ∧
      Ready a t next count a.n 0 ∧ next.nref = s.nref ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final next count ∧
      ScanLine.Prefix fullLayouts fullProgram eofSuccessSource scope .normal final := by
  let lineState : LexState := { s with line := s.line+1 }
  have bounded : lineState.Bounded a := by
    rcases ready.bounded with ⟨ntok,nref,depth,_,base,seen,first,second⟩
    exact ⟨ntok,nref,depth,by dsimp [lineState]; omega,base,seen,first,second⟩
  have maxInput : a.n ≤ 16777214 := ready.current.1.1.1.1
  obtain ⟨p,leadChecked,pReady,pEffect,pAgree,pLocal⟩ := eof_scalar_exact
    (c := { c with todo := .stmt tail :: c.todo }) (next := lineState) (ready.todo _) ready.reads
    (lead_exec a s count a.n (by omega)) rfl rfl bounded ready.credit (by
      simp [lineState,leadEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  let cursorEnv := ("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::inputs a lineState count a.n
  have cursorReads : Inputs p cursorEnv := inputs_of_agrees pAgree (by
    simp [cursorEnv,lineState,leadEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,cursorChecked,qReady,qEffect,qAgree,qLocal⟩ := eof_scalar_exact
    (c := { p with todo := .stmt (.seq dedents eofKind) :: .stmt last :: c.todo }) (pReady.todo _) cursorReads
    (cursor_exec (("$rangeEnd325",u64 count)::inputs a lineState count a.n)) rfl rfl
    pReady.bounded pReady.credit (by
      simp [inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have qReads : Inputs q (loopEnv a lineState count a.n 1) := inputs_of_agrees qAgree (by
    simp [loopEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have sourceLead : RootView a p (raisedScope scope s) lineState count := by
    simpa [lineState,stateWithField,stateWriteValue,raisedScope] using view.write_state (field := "line") (n := s.line+1)
      (by decide) pReady.current pReady.consumedRead ⟨pLocal.2.1.trans view.heap.1,pLocal.2.2.1.trans view.heap.2⟩
  have sourceCursor := (sourceLead.with_todo (todo := .stmt (.seq dedents eofKind)::.stmt last::c.todo)).eof_local qReady qLocal
  obtain ⟨r,loopScope,loopChecked,rEffect,rReady,sourceLoopView,sourceLoop⟩ := eof_loop_source_joint helpers
    (qReady.todo (.stmt eofKind::.stmt last::c.todo)) (sourceCursor.with_todo (todo := .stmt eofKind::.stmt last::c.todo)) qReads enabled
  obtain ⟨k,kindChecked,kReady,kEffect,kAgree,kLocal⟩ := eof_scalar_exact
    (c := { r with todo := .stmt last :: c.todo }) (rReady.todo _) rReady.reads
    (kind_exec (inputs a (emitted lineState (count-1)) count a.n)) rfl rfl
    rReady.bounded rReady.credit (by
      simp [inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have kindRead : Inputs k [("$callArgument331",u32 9)] :=
    inputs_of_agrees kAgree (by simp [Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have sourceKind := (sourceLoopView.with_todo (todo := .stmt last::c.todo)).eof_local kReady kLocal
  obtain ⟨t,final,lastChecked,tReady,tEffect,sourceLastView,sourceLast⟩ := eof_last_source_joint helpers
    (kReady.todo c.todo) (sourceKind.with_todo (todo := c.todo)) kindRead enabled
  have checked := Hoare.CoreRules.checked_seq leadChecked
    (Hoare.CoreRules.checked_seq (Hoare.CoreRules.checked_seq cursorChecked (Hoare.CoreRules.checked_seq loopChecked kindChecked)) lastChecked)
  exact ⟨t,_,final,by
    have shape : success = .seq lead tail := rfl
    simpa only [shape] using checked,tReady,rfl,
    pEffect.trans (qEffect.trans (rEffect.trans (kEffect.trans tEffect))),sourceLastView,
    (eof_raise_source view line).append (sourceLoop.append sourceLast)⟩

#print axioms eof_success_source_joint
end S6.LexSpans
