import S4Shape.V2.Prep.RootEofLoopCoverage
import S4Shape.V2.Prep.RootEofGate

-- @ref LLP 0002.003#118-s4-the-route — expose the actual allocation-free path from the enabled EOF branch to its range-loop header.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

 def rootEofLoopTail (suffix : List Task) : List Task :=
   .stmt Eof.eofKind :: .stmt Eof.last :: .stmt returnSetup :: suffix

 theorem root_eof_loop_entry
     (a : EntryInput) (entry c : Config) (s : LexState) (count consumed : Nat)
     (ready : Eof.Ready a c s count consumed count) (line : s.line ≤ a.n) (enabled : s.nref = 0)
     (todo : c.todo = .stmt returnSetup :: entry.todo) :
     ∃ base n, let next := {s with line := s.line+1};
       Steps lexerS3 n {c with todo := .stmt Eof.success :: c.todo}
         {base with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody none :: base.todo} ∧
       base.frame = c.frame ∧ base.state.nextCell = c.state.nextCell ∧
       Eof.Ready a base next count consumed count ∧ Inputs base (Eof.loopEnv a next count consumed 1) ∧
       base.todo = rootEofLoopTail entry.todo := by
  let lineState : LexState := {s with line := s.line+1}
  have bounded : lineState.Bounded a := by
    rcases ready.bounded with ⟨ntok,nref,depth,_,base,seen,first,second⟩
    exact ⟨ntok,nref,depth,by dsimp [lineState]; omega,base,seen,first,second⟩
  have maxInput : a.n ≤ 16777214 := ready.current.1.1.1.1
  obtain ⟨p,leadChecked,pReady,pEffect,pAgree,pAllocation⟩ := eof_scalar_no_allocation
    (c := {c with todo := .stmt Eof.tail :: c.todo}) (next := lineState) (ready.todo _) ready.reads
    (Eof.lead_exec a s count consumed (by omega)) rfl rfl bounded ready.credit (by
      simp [lineState,Eof.leadEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  let cursorEnv := ("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::Eof.inputs a lineState count consumed
  have cursorReads : Inputs p cursorEnv := inputs_of_agrees pAgree (by
    simp [cursorEnv,lineState,Eof.leadEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,cursorChecked,qReady,qEffect,qAgree,qAllocation⟩ := eof_scalar_no_allocation
    (c := {p with todo := .stmt (.seq Eof.dedents Eof.eofKind) :: .stmt Eof.last :: c.todo}) (pReady.todo _) cursorReads
    (Eof.cursor_exec (("$rangeEnd325",u64 count)::Eof.inputs a lineState count consumed)) rfl rfl
    pReady.bounded pReady.credit (by simp [Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have qReads : Inputs q (Eof.loopEnv a lineState count consumed 1) := inputs_of_agrees qAgree (by
    simp [Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have leadPath := checked_seq_left_steps (c := c) leadChecked
  have pTodo : p.todo = .stmt Eof.tail :: c.todo := by cases leadChecked.segment; assumption
  let group : Stmt := .seq Eof.cursorSetup (.seq Eof.dedents Eof.eofKind)
  have shape : Eof.tail = .seq group Eof.last := rfl
  have split1 : step lexerS3 p = .next {p with todo := .stmt group :: .stmt Eof.last :: c.todo} :=
    source_seq_step (by simpa only [shape] using pTodo)
  have split2 := source_seq_step (c := {p with todo := .stmt group :: .stmt Eof.last :: c.todo}) rfl
  have qTodo : q.todo = .stmt (.seq Eof.dedents Eof.eofKind) :: .stmt Eof.last :: c.todo := by
    cases cursorChecked.segment; assumption
  have split3 := source_seq_step qTodo
  let rest := .stmt Eof.eofKind :: .stmt Eof.last :: c.todo
  let base := {q with todo := rest}
  have whileStep : step lexerS3 {base with todo := .stmt Eof.dedents :: rest} =
      .next {base with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody none :: rest} := by
    rw [Eof.dedents_shape]
    exact step_while lexerS3 base Eof.loopPrep Eof.loopBody Eof.loopTest Eof.loopAnn
  have path := leadPath.trans ((Steps.single split1).trans ((Steps.single split2).trans
    (cursorChecked.segment.path.trans ((Steps.single split3).trans (Steps.single whileStep)))))
  refine ⟨base,_,path,qEffect.1.trans pEffect.1,qAllocation.trans pAllocation,qReady.todo _,qReads,?_⟩
  simp only [base,rest,todo,rootEofLoopTail]

#print axioms root_eof_loop_entry
end S4Shape.Callee
