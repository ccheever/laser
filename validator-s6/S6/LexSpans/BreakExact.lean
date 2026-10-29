import S6.LexSpans.OutputView
import Validator.Showcase.LexerCore.RootRecovery.FinishFacts
import Validator.Showcase.LexerCore.RootRecovery.RootClauses

/-!
[inferred] On refusal twenty, consumed advances to next while base stays at
the failed line. The real nearest-loop break then checks the outer invariant.
-- @ref LLP 0002.003.001#8-the-s6-pilot — expose exact break bytes/init and consumed value.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open RootSplit RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {origin c : Config}

theorem break_progress_exact (scanned : ScannedReady a origin l s old depth refusal badCol)
    (nonzero : refusal ≠ 0) (twenty : s.nref+1 = 20)
    (ready : RecoveredReady a c s l.header.count depth l.next refusal badCol)
    (todo : c.todo = .stmt stopBody :: .stmt advance :: marker l.header.s.base a.n) :
    ∃ t, Path a c t ∧ ExitInfo a t (refusalState s depth) l.header.count l.next ∧ t.state.mem=c.state.mem ∧ t.state.initialized=c.state.initialized := by
  let count := l.header.count
  let env := commonEnv a (refusalState s depth) count count depth l.next refusal badCol
  have facts := scanned_arithmetic scanned
  have stopShape : stopBody = .seq stopFirst (.seq stopSecond .breakLoop) := rfl
  have shapeTodo : c.todo = .stmt (.seq stopFirst (.seq stopSecond .breakLoop)) :: .stmt advance :: marker l.header.s.base a.n := by
    simpa only [stopShape] using todo
  have first := unroll_seq (a := a) ready.current.2.1 shapeTodo
  let c1 := { c with todo := .stmt stopFirst :: .stmt (.seq stopSecond .breakLoop) :: .stmt advance :: marker l.header.s.base a.n }
  obtain ⟨p,one,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := pure_run (c := c1)
    (Split.live_todo ready.current.2.1 _) ready.reads rfl (stop_first_exec l.next env
      (by simp [env,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept]))
  let env' := ("$assignmentRhs297",u64 l.next)::env
  have pInputs : Inputs p env' := inputs_of_agrees pAgree (by
    simp [env',env,commonEnv,refusalState,depthState,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have pLive := ready.current.2.1.local pFrame pCallers pEffect
  have second := unroll_seq (a := a) pLive pTodo
  let c2 := { p with todo := .stmt stopSecond :: .stmt .breakLoop :: .stmt advance :: marker l.header.s.base a.n }
  obtain ⟨q,two,qTodo,qFrame,qCallers,qEffect,qAgree⟩ := pure_run (c := c2)
    (Split.live_todo pLive _) pInputs rfl (stop_second_exec l.next env'
      (by simp [env',CoreRules.Symbolic.read,Option.toExcept]))
  have localEffect : CoreRules.LocalEffect c.frame protectedNames c.state q.state :=
    pEffect.trans (by simpa only [c1,c2,pFrame] using qEffect)
  have frame : q.frame = c.frame := qFrame.trans pFrame
  have callers : q.callers = c.callers := qCallers.trans pCallers
  have qStateReads : Inputs q ((refusalState s depth).values "s@5117" ++
      [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) :=
    inputs_of_agrees qAgree (by simp [env',env,commonEnv,refusalState,depthState,LexState.values,
      CoreRules.Symbolic.read,Option.toExcept])
  have current := current_local ready.current frame callers localEffect ready.current.2.2.2.1 rfl rfl qStateReads
  have stack := stack_paid (stack_local ready.stack localEffect)
    (Nat.le_of_lt facts.2.2.2.2.1) facts.2.2.2.2.2.1
  have consumedRead : Inputs q [("consumed@5293",u64 l.next)] := inputs_of_agrees qAgree (by
    simp [CoreRules.Symbolic.read,Option.toExcept])
  have broken : step lexerS3 q = .next { q with todo := .loopBreak annotation :: outerRest } := by
    have step := CoreRules.step_breakLoop lexerS3 q
      (rest := .stmt advance :: marker l.header.s.base a.n)
      (todo := .loopBreak annotation :: outerRest) (by rfl)
    have eq := Split.restore_todo qTodo
    simpa only [eq] using step
  have third := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a current.2.1 broken
  let c3 := { q with todo := .loopBreak annotation :: outerRest }
  have exitStep : step lexerS3 c3 = .next { q with todo := outerRest } := by
    exact CoreRules.step_loopBreak lexerS3 { q with todo := outerRest } (root_clauses (c := q) current stack)
  have fourth := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a (Split.live_todo current.2.1 _) exitStep
  let final := { q with todo := outerRest }
  have finalCurrent : Current a final (refusalState s depth) count :=
    ⟨current.1,Split.live_todo current.2.1 _,current.2.2.1,current.2.2.2.1,current.2.2.2.2⟩
  have ledger := scanned.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 nonzero
  have budget : RootBudget a { refusalState s depth with base := l.next } count := by
    simpa only [←recovered_eq] using ledger.1
  have exited : ExitInfo a final (refusalState s depth) count l.next :=
    ⟨finalCurrent,facts.2.2.1,Nat.le_of_lt facts.2.2.2.2.1,
      facts.2.2.2.2.2.1,(by intro small; change s.nref+1 < 20 at small; omega),stack,budget,consumedRead,rfl⟩
  exact ⟨final,first.trans (one.trans (second.trans (two.trans (third.trans fourth)))),exited,localEffect.2.1,localEffect.2.2.1⟩

#print axioms break_progress_exact
end S6.LexSpans
