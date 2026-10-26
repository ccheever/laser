import S4Shape.V2.Prep.RootRecoveryPrimitives

-- @ref LLP 0002.003#118-s4-the-route — retain exact allocation equality in the frozen refusal-recovery execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.Recovery
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {origin c t : Config}

theorem root_recovery_restore_no_allocation (scanned : ScannedReady a origin l s old depth refusal badCol)
    (live : LiveFrame LaserFragment.fn_935 c)
    (frame : c.frame = origin.frame) (callers : c.callers = origin.callers)
    (effect : CoreRules.LocalEffect origin.frame protectedNames origin.state c.state)
    (reads : Inputs c (commonEnv a s old l.header.count depth l.next refusal badCol))
    (todo : c.todo = .stmt restoreSetup :: rest) :
    ∃ t, Path a c t ∧ Ready a t s l.header.count depth l.next refusal badCol ∧
      IndentStack a t a.scratch l.header.count s.base ∧ t.todo = rest ∧ t.state.nextCell = c.state.nextCell := by
  let count := l.header.count
  let part1 : Stmt := .seq restoreRange (.seq restoreCursor copyLoop)
  have shapeTodo : c.todo = .stmt (.seq restoreLead part1) :: rest := by simpa only [restore_shape] using todo
  have first := unroll_seq (a := a) live shapeTodo
  let c1 := { c with todo := .stmt restoreLead :: .stmt part1 :: rest }
  obtain ⟨p,lead,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := pure_run (c := c1)
    (Split.live_todo live _) reads rfl (lead_exec a s old count depth l.next refusal badCol)
  have commonReads : Inputs p (commonEnv a s count count depth l.next refusal badCol) :=
    inputs_of_agrees pAgree (by simp [leadEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have allLocal : CoreRules.LocalEffect origin.frame protectedNames origin.state p.state :=
    effect.trans (by simpa only [c1,frame] using pEffect)
  have pReady : Ready a p s count depth l.next refusal badCol :=
    initial_ready scanned (pFrame.trans frame) (pCallers.trans callers) allLocal commonReads
  have leadReads : Inputs p (leadEnv a s count count depth l.next refusal badCol) :=
    inputs_of_agrees pAgree (by simp [leadEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have second := unroll_seq (a := a) pReady.live pTodo
  let c2 := { p with todo := .stmt restoreRange :: .stmt (.seq restoreCursor copyLoop) :: rest }
  obtain ⟨q,range,qTodo,qFrame,qCallers,qEffect,qAgree⟩ := pure_run (c := c2)
    (Split.live_todo pReady.live _) leadReads rfl (range_exec a s count count depth l.next refusal badCol)
  have qReady := pReady.local qFrame qCallers qEffect (inputs_of_agrees qAgree (by
    simp [rangeEnv,leadEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept]))
  have rangeReads : Inputs q (rangeEnv a s count count depth l.next refusal badCol) :=
    inputs_of_agrees qAgree (by simp [rangeEnv,leadEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have third := unroll_seq (a := a) qReady.live qTodo
  let c3 := { q with todo := .stmt restoreCursor :: .stmt copyLoop :: rest }
  obtain ⟨r,cursor,rTodo,rFrame,rCallers,rEffect,rAgree⟩ := pure_run (c := c3)
    (Split.live_todo qReady.live _) rangeReads rfl (cursor_exec a s count count depth l.next refusal badCol)
  have rReady := qReady.local rFrame rCallers rEffect (inputs_of_agrees rAgree (by
    simp [cursorEnv,rangeEnv,leadEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept]))
  have loopReads : Inputs r (loopEnv a s count depth l.next refusal badCol 0) :=
    inputs_of_agrees rAgree (by simp [loopEnv,cursorEnv,rangeEnv,leadEnv,commonEnv,LexState.values,
      CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨t,loop,tEffect,⟨tReady,stack⟩,epoch⟩ := root_recovery_loop_no_allocation a { r with todo := rest } s count depth l.next refusal badCol
    (rReady.todo _) loopReads
  have loopPath : Path a r t := by
    have eq := Split.restore_todo rTodo
    simpa only [eq] using checked_path loop tEffect
  have tTodo : t.todo = rest := by cases loop.segment with | normal _ todo _ => exact todo
  exact ⟨t,first.trans (lead.trans (second.trans (range.trans (third.trans (cursor.trans loopPath))))),tReady,stack,tTodo,epoch.trans (rEffect.1.trans (qEffect.1.trans pEffect.1))⟩

#print axioms root_recovery_restore_no_allocation
end S4Shape.Callee
