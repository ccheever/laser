import S6.LexSpans.RecoveryAdvanceJoint
import S6.LexSpans.BreakJoint
import Validator.Showcase.LexerCore.RootRecovery.Advance
import Validator.Showcase.LexerCore.RootRecovery.Break

/-!
[inferred] The checked equality selects exactly the stop at twenty. Both
branches run their actual continuations and establish the shared Progressed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired refusal normal/break continuation.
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

theorem finish_recovery_source_joint (scanned : ScannedReady a origin l s old depth refusal badCol)
    (nonzero : refusal ≠ 0) (ready : RecoveredReady a c s l.header.count depth l.next refusal badCol)
    (source : LineSource a c scope l (refusalState s depth) l.header.count depth refusal badCol)
    (todo : c.todo = .stmt stopPart :: .stmt advance :: marker l.header.s.base a.n) :
    ∃ t final mode, Path a c t ∧ NextLine a l.header.s.base t final mode ∧
      ScanLine.Prefix fullLayouts fullProgram [stopStatementSource,advanceSource] scope mode final := by
  let count := l.header.count
  let env := commonEnv a (refusalState s depth) count count depth l.next refusal badCol
  have small : s.nref+1 ≤ 20 := ready.current.2.2.2.1.2.1
  have shape : stopPart = .ite stopPrep stopTest stopBody .skip := rfl
  have shapeTodo : c.todo = .stmt (.ite stopPrep stopTest stopBody .skip) :: .stmt advance :: marker l.header.s.base a.n := by
    simpa only [shape] using todo
  have first := unroll_ite (a := a) ready.current.2.1 shapeTodo
  let c1 := { c with todo := .stmt stopPrep :: .branch stopTest stopBody .skip :: .stmt advance :: marker l.header.s.base a.n }
  obtain ⟨p,prepared,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := pure_run (c := c1)
    (Split.live_todo ready.current.2.1 _) ready.reads rfl (stop_prep_exec (s.nref+1) env
      (by simp [env,commonEnv,refusalState,depthState,LexState.values,CoreRules.Symbolic.read,Option.toExcept]))
  have pReads : Inputs p env := inputs_of_agrees pAgree (by
    simp [stopEnv,env,commonEnv,refusalState,depthState,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have pReady := ready.local pFrame pCallers pEffect pReads
  have sourceP := source.at_ir pReady.current
    (by intro nv member; cases List.mem_singleton.mp member; exact pReads ("consumed@5293",u64 a.n) (by simp [env,commonEnv]))
    ⟨pEffect.2.1.trans source.view.heap.1,pEffect.2.2.1.trans source.view.heap.2⟩
  have sourceTest : ExprPath fullLayouts fullProgram (.binary .eq (.field "s" "nref") (.num .size 20)) scope
      (.bool (decide (s.nref+1=20))) scope := by
    have tested := nat_eq (layouts := fullLayouts) (p := fullProgram)
      (ExprPath.field (state_read (field := "nref") source.view.fields (by rfl)))
      (ExprPath.num (k := .size) (n := 20) (by decide)) (by change s.nref+1<2^64; omega) (by decide)
    have eq : (s.nref+1==20) = decide (s.nref+1=20) := by apply Bool.eq_iff_iff.mpr; simp
    simpa only [refusalState,depthState,eq] using tested
  have tested := stop_condition pAgree small
  by_cases twenty : s.nref+1 = 20
  · have eval : evalBool p.frame p.state stopTest = .ok true := by simpa [twenty] using tested
    have selected := select_branch (a := a) pReady.current.2.1 pTodo eval
    let c2 := { p with todo := .stmt stopBody :: .stmt advance :: marker l.header.s.base a.n }
    obtain ⟨t,path,info,view,sourceBreak⟩ := break_source_joint scanned nonzero twenty (pReady.todo c2.todo)
      (sourceP.with_todo (todo := c2.todo)) rfl
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram [stopStatementSource,advanceSource] scope .breakLoop
        (put scope "consumed" (Val.nat .size l.next)) := by
      apply ScanLine.Prefix.branch (by simpa only [twenty,decide_true] using sourceTest)
      simpa only [ite_true,List.append_eq] using sourceBreak.append_exit (suffix := [advanceSource]) (by intro same; cases same)
    exact ⟨t,put scope "consumed" (Val.nat .size l.next),.breakLoop,first.trans (prepared.trans (selected.trans path)),next_line_exit info view,sourcePath⟩
  · have eval : evalBool p.frame p.state stopTest = .ok false := by simpa [twenty] using tested
    have selected := select_branch (a := a) pReady.current.2.1 pTodo eval
    let c2 := { p with todo := .stmt .skip :: .stmt advance :: marker l.header.s.base a.n }
    obtain ⟨q,skipped,qTodo,qFrame,qCallers,qEffect,qAgree⟩ := pure_run (c := c2)
      (Split.live_todo pReady.current.2.1 _) pReads rfl
      (show CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env .skip =
        .ok (env,none) from rfl)
    have qReads : Inputs q env := inputs_of_agrees qAgree (by
      simp [env,commonEnv,refusalState,depthState,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
    have qReady := pReady.local qFrame qCallers qEffect qReads
    have sourceQ := sourceP.at_ir qReady.current
      (by intro nv member; cases List.mem_singleton.mp member; exact qReads ("consumed@5293",u64 a.n) (by simp [env,commonEnv]))
      ⟨qEffect.2.1.trans sourceP.view.heap.1,qEffect.2.2.1.trans sourceP.view.heap.2⟩
    obtain ⟨t,path,progress,sourceAdvance⟩ := recovery_advance_source_joint scanned nonzero (by omega) qReady sourceQ qTodo
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram [stopStatementSource,advanceSource] scope .normal
        (putField scope "s" "base" (Val.nat .size l.next)) := by
      apply ScanLine.Prefix.branch (by simpa only [twenty,decide_false] using sourceTest)
      simpa only [Bool.false_eq_true,↓reduceIte,List.nil_append] using sourceAdvance
    exact ⟨t,putField scope "s" "base" (Val.nat .size l.next),.normal,first.trans (prepared.trans (selected.trans (skipped.trans path))),progress,sourcePath⟩

#print axioms finish_recovery_source_joint
end S6.LexSpans
