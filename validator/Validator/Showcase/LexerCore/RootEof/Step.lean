import Validator.Showcase.LexerCore.RootEof.Stage

/-!
[inferred] Owned prefix: RootEof/. EOF dedent loop and reserved EOF token; suppress emissions after any refusal.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

theorem eof_step (a : EntryInput) (helpers : HelperSummaries a) :
    EofCorrect a := by
  intro c exited
  obtain ⟨s,count,consumed,current,line,base,consumedBound,full,stack,budget,consumedRead,todo⟩ := exited
  have credit : Credit a s.ntok count := by
    have lower := stack.1
    rcases budget.2.2.2 with ⟨bound,capacity⟩
    change s.ntok + ((count-1) + pendingNewline { s with base := consumed } +
      2*(a.n-consumed) + 1) ≤ 2*a.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : Eof.Ready a c s count consumed count := ⟨current,stack,consumedRead,credit⟩
  let baseConfig := { c with todo := [.stmt returnSetup] }
  obtain ⟨t,next,checked,tReady,nref,effect⟩ := Eof.eof_checked a helpers baseConfig s count consumed
    (ready.todo _) line
  have path : Path a c t := by
    have start : { baseConfig with todo := .stmt eof :: baseConfig.todo } = c := Split.restore_todo todo
    simpa only [start] using Eof.checked_path checked effect
  have scalarInputs := tReady.current.2.2.2.2.1
  have stateInputs : Inputs t (next.values "s@5117" ++ [("count@5214",u64 count)]) := by
    intro nv member
    apply scalarInputs nv
    simpa only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] using
      (List.mem_append.mp member).elim Or.inl (fun h => Or.inr (Or.inl (by simpa using h)))
  have resources : RootResources a t next count :=
    ⟨tReady.current.1,tReady.bounded,stateInputs,tReady.current.2.2.2.2.2.1,tReady.credit,
      tReady.current.2.2.2.2.2.2,Eof.stack_paid tReady.stack consumedBound (Nat.le_refl _)⟩
  have endTodo : t.todo = [.stmt returnSetup] := by cases checked.segment <;> assumption
  exact ⟨t,path,next,count,consumed,tReady.live,tReady.current.2.2.1,resources,consumedBound,
    (fun small => (full (by simpa only [nref] using small)).2),tReady.consumedRead,endTodo⟩

#print axioms eof_step

end Validator.Showcase.FragmentV1.Lexer.RootSplit
