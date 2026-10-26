import S4Shape.V2.Prep.RootRecoveryAdvance
import S4Shape.V2.Prep.RootRecoveryBreak

-- @ref LLP 0002.003#118-s4-the-route — retain exact allocation equality in the frozen refusal-recovery execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.Recovery
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {origin c t : Config}

theorem root_recovery_finish_no_allocation (scanned : ScannedReady a origin l s old depth refusal badCol)
    (nonzero : refusal ≠ 0) (ready : RecoveredReady a c s l.header.count depth l.next refusal badCol)
    (todo : c.todo = .stmt stopPart :: .stmt advance :: marker l.header.s.base a.n) :
    ∃ t, Path a c t ∧ Progressed a l.header.s.base t ∧ t.state.nextCell = c.state.nextCell := by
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
    obtain ⟨t,path,progress,epoch⟩ := root_recovery_break_no_allocation scanned nonzero twenty (pReady.todo c2.todo) rfl
    exact ⟨t,first.trans (prepared.trans (selected.trans path)),progress,epoch.trans pEffect.1⟩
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
    obtain ⟨t,path,progress,epoch⟩ := root_recovery_advance_no_allocation scanned nonzero (by omega) qReady qTodo
    exact ⟨t,first.trans (prepared.trans (selected.trans (skipped.trans path))),progress,epoch.trans (qEffect.1.trans pEffect.1)⟩

#print axioms root_recovery_finish_no_allocation
end S4Shape.Callee
