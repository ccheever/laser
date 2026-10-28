import S6.LexSpans.RestoreLoopJoint
import S6.LexSpans.CountReset
import Validator.Showcase.LexerCore.RootRecovery.Setup

/-!
[inferred] Restore the saved count and every saved level along the original
sequence tree, ending at the first refusal-field subtree.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired count/stack restoration setup.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {origin c : Config}

theorem restore_setup_source_joint (scanned : ScannedReady a origin l s old depth refusal badCol)
    (live : LiveFrame LaserFragment.fn_935 c)
    (frame : c.frame = origin.frame) (callers : c.callers = origin.callers)
    (effect : CoreRules.LocalEffect origin.frame protectedNames origin.state c.state)
    (reads : Inputs c (commonEnv a s old l.header.count depth l.next refusal badCol))
    (source : LineSource a origin scope l s old depth refusal badCol)
    (todo : c.todo = .stmt restoreSetup :: rest) :
    ∃ t final, Path a c t ∧ Ready a t s l.header.count depth l.next refusal badCol ∧
      IndentStack a t a.scratch l.header.count s.base ∧ t.todo = rest ∧
      LineSource a t final l s l.header.count depth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram [.set (.local "count") (.var "saved_count"),
        .forRange "j" (.num .size 0) (.var "count") restoreBodySource] scope .normal final := by
  let count := l.header.count
  let part1 : Validator.Showcase.FragmentV1.Stmt := .seq restoreRange (.seq restoreCursor copyLoop)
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
  have heapP : Joint.Entry.heap p scope :=
    ⟨allLocal.2.1.trans source.view.heap.1,allLocal.2.2.1.trans source.view.heap.2⟩
  have sourceP := source.reset_count (recovery_current pReady) (recovery_consumed pReady) heapP
  have sourceQ := sourceP.recovery_local qReady qEffect
  have sourceR := sourceQ.recovery_local rReady rEffect
  obtain ⟨t,final,loop,loopPathRaw,tReady,stack,finalSource,sourceLoop,roots⟩ := restore_loop_source_joint
    (rReady.todo rest) (sourceR.with_todo (todo := rest)) loopReads
  have loopPath : Path a r t := by
    have eq := Split.restore_todo rTodo
    simpa only [eq] using loopPathRaw
  have tTodo : t.todo = rest := by cases loop.segment with | normal _ todo _ => exact todo
  have countPath : ScanLine.Prefix fullLayouts fullProgram [.set (.local "count") (.var "saved_count")] scope .normal
      (put scope "count" (Val.nat .size l.header.count)) :=
    ScanLine.Prefix.setLocal source.view.writableCount (ExprPath.var source.savedCount) ScanLine.Prefix.nil
  exact ⟨t,final,first.trans (lead.trans (second.trans (range.trans (third.trans (cursor.trans loopPath))))),tReady,stack,tTodo,
    finalSource,countPath.append sourceLoop⟩

#print axioms restore_setup_source_joint

end S6.LexSpans
