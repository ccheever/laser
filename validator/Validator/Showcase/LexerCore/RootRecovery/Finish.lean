import Validator.Showcase.LexerCore.RootRecovery.Advance
import Validator.Showcase.LexerCore.RootRecovery.Break

/-!
[inferred] The checked equality selects exactly the stop at twenty. Both
branches run their actual continuations and establish the shared Progressed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — refusal exit composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {origin c : Config}

theorem finish_recovery (scanned : ScannedReady a origin l s old depth refusal badCol)
    (nonzero : refusal ≠ 0) (ready : RecoveredReady a c s l.header.count depth l.next refusal badCol)
    (todo : c.todo = .stmt stopPart :: .stmt advance :: marker l.header.s.base a.n) :
    ∃ t, Path a c t ∧ Progressed a l.header.s.base t := by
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
  have tested := stop_condition pAgree small
  by_cases twenty : s.nref+1 = 20
  · have eval : evalBool p.frame p.state stopTest = .ok true := by simpa [twenty] using tested
    have selected := select_branch (a := a) pReady.current.2.1 pTodo eval
    let c2 := { p with todo := .stmt stopBody :: .stmt advance :: marker l.header.s.base a.n }
    obtain ⟨t,path,progress⟩ := break_progress scanned nonzero twenty (pReady.todo c2.todo) rfl
    exact ⟨t,first.trans (prepared.trans (selected.trans path)),progress⟩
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
    obtain ⟨t,path,progress⟩ := advance_progress scanned nonzero (by omega) qReady qTodo
    exact ⟨t,first.trans (prepared.trans (selected.trans (skipped.trans path))),progress⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
