import Validator.Showcase.LexerCore.RootRecovery.FinishFacts

/-!
[inferred] Earlier refusals execute the ordinary base assignment and actual
outer back edge, with the charged restored stack and conditional ledger.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict root cursor progress after recovery.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {origin c : Config}

theorem advance_progress (scanned : ScannedReady a origin l s old depth refusal badCol)
    (nonzero : refusal ≠ 0) (small : s.nref+1 < 20)
    (ready : RecoveredReady a c s l.header.count depth l.next refusal badCol)
    (todo : c.todo = .stmt advance :: marker l.header.s.base a.n) :
    ∃ t, Path a c t ∧ Progressed a l.header.s.base t := by
  let count := l.header.count
  let env := commonEnv a (refusalState s depth) count count depth l.next refusal badCol
  have facts := scanned_arithmetic scanned
  obtain ⟨p,path,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := pure_run ready.current.2.1 ready.reads todo
    (advance_exec l.next env (by simp [env,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept]))
  have reads : Inputs p (commonEnv a (recovered l s depth) count count depth l.next refusal badCol) :=
    inputs_of_agrees pAgree (by simp [env,commonEnv,refusalState,depthState,recovered,restoredDepth,
      LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have bounded : (recovered l s depth).Bounded a := by
    rcases ready.current.2.2.2.1 with ⟨ntok,nref,dep,line,_,seen,first,second⟩
    exact ⟨ntok,nref,dep,line,facts.2.2.2.2.2.1,seen,first,second⟩
  have current := current_local ready.current pFrame pCallers pEffect bounded rfl rfl (current_reads reads)
  have stack := stack_paid (stack_local ready.stack pEffect)
    (Nat.le_of_lt facts.2.2.2.2.1) facts.2.2.2.2.2.1
  have nextStep : step lexerS3 p = .next { p with todo := headTasks (some [a.n-l.header.s.base]) } := by
    have step := CoreRules.step_loopNext lexerS3 { p with todo := outerRest }
      (prep := RootSplit.prep) (cond := condition) (ann := annotation) (body := body)
      (rank := [a.n-l.header.s.base])
    have todo' : p.todo = .loopNext RootSplit.prep condition annotation body [a.n-l.header.s.base] :: outerRest := pTodo
    have eq := Split.restore_todo todo'
    simpa only [headTasks,eq] using step
  have live := current.2.1
  have back := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a live nextStep
  let final := { p with todo := headTasks (some [a.n-l.header.s.base]) }
  have finalCurrent : Current a final (recovered l s depth) count :=
    ⟨current.1,Split.live_todo live _,current.2.2.1,current.2.2.2.1,current.2.2.2.2⟩
  obtain ⟨rootInv,reserve⟩ := recovered_root_invariant scanned nonzero small finalCurrent stack
  let h : Head := ⟨final,recovered l s depth,count,some [a.n-l.header.s.base]⟩
  have constants : Inputs final [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] :=
    inputs_of_agrees pAgree (by simp [env,commonEnv,refusalState,depthState,LexState.values,
      CoreRules.Symbolic.read,Option.toExcept])
  have rank : a.n-l.next < a.n-l.header.s.base := by
    have baseEq := scanned.2.2.2.2.1
    omega
  have header : HeaderInv a h := ⟨rootInv,reserve,Split.live_todo live _,current.2.2.1,constants,rfl,
    Or.inr ⟨_,rfl,rank⟩⟩
  exact ⟨final,path.trans back,Or.inr ⟨h,header,rfl,by
    have baseEq := scanned.2.2.2.2.1
    change l.header.s.base < l.next
    omega⟩⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
