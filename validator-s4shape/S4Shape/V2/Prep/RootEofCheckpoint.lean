import S4Shape.V2.Prep.ResourceRows
import Validator.Showcase.LexerCore.RootEof.Finish

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's enabled EOF prefix up to its final emit, retaining the original credit and complete source admission.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem checked_seq_left_steps {left right : Stmt} {c middle : Config}
    (first : CoreRules.Checked p a left {c with todo := .stmt right :: c.todo} .normal [] middle) :
    Steps p (1+first.count) {c with todo := .stmt (.seq left right) :: c.todo} middle :=
  (Steps.single (step_seq p c left right)).trans first.segment.path

 theorem root_eof_enabled_checkpoint
    (a : EntryInput) (entry c : Config) (s : LexState) (count consumed : Nat)
    (ready : Eof.Ready a c s count consumed count) (line : s.line ≤ a.n) (enabled : s.nref = 0)
    (todo : c.todo = .stmt returnSetup :: entry.todo) :
    ∃ p n, Steps lexerS3 n {c with todo := .stmt Eof.success :: c.todo} p ∧
      p.frame = c.frame ∧ (∃ tail, p.todo = .stmt Eof.lastCall :: tail) ∧
      EmitSiteFacts .root a entry p (rootWrites a) := by
  let lineState : LexState := {s with line := s.line+1}
  have bounded : lineState.Bounded a := by
    rcases ready.bounded with ⟨ntok,nref,depth,_,base,seen,first,second⟩
    exact ⟨ntok,nref,depth,by dsimp [lineState]; omega,base,seen,first,second⟩
  have maxInput : a.n ≤ 16777214 := ready.current.1.1.1.1
  obtain ⟨p,leadChecked,pReady,pEffect,pAgree⟩ := Eof.scalar
    (c := {c with todo := .stmt Eof.tail :: c.todo}) (next := lineState) (ready.todo _) ready.reads
    (Eof.lead_exec a s count consumed (by omega)) rfl rfl bounded ready.credit (by
      simp [lineState,Eof.leadEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  let cursorEnv := ("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::Eof.inputs a lineState count consumed
  have cursorReads : Inputs p cursorEnv := inputs_of_agrees pAgree (by
    simp [cursorEnv,lineState,Eof.leadEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,cursorChecked,qReady,qEffect,qAgree⟩ := Eof.scalar
    (c := {p with todo := .stmt (.seq Eof.dedents Eof.eofKind) :: .stmt Eof.last :: c.todo}) (pReady.todo _) cursorReads
    (Eof.cursor_exec (("$rangeEnd325",u64 count)::Eof.inputs a lineState count consumed)) rfl rfl
    pReady.bounded pReady.credit (by simp [Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have qReads : Inputs q (Eof.loopEnv a lineState count consumed 1) := inputs_of_agrees qAgree (by
    simp [Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨r,loopChecked,rReady,rEffect⟩ := Eof.dedents_checked a (helper_summaries a)
    {q with todo := .stmt Eof.eofKind :: .stmt Eof.last :: c.todo} lineState count consumed (qReady.todo _) qReads enabled
  obtain ⟨k,kindChecked,kReady,kEffect,kAgree⟩ := Eof.scalar
    (c := {r with todo := .stmt Eof.last :: c.todo}) (rReady.todo _) rReady.reads
    (Eof.kind_exec (Eof.inputs a (Eof.emitted lineState (count-1)) count consumed)) rfl rfl
    rReady.bounded rReady.credit (by simp [Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have kindRead : Inputs k [("$callArgument331",u32 9)] :=
    inputs_of_agrees kAgree (by simp [CoreRules.Symbolic.read,Option.toExcept])
  let finalState := Eof.emitted lineState (count-1)
  let env := ("$callArgument331",u32 9)::Eof.inputs a finalState count consumed
  have reads : Inputs k env := kindRead.join kReady.reads
  let env' := [("$callArgument333",u64 a.n),("$callArgument332",u64 a.n),("$callArgument331",u32 9)] ++
    Eof.inputs a finalState count consumed
  obtain ⟨u,first,uReady,uEffect,uAgree⟩ := Eof.scalar
    (c := {k with todo := .stmt (.seq Eof.lastCol Eof.lastCall) :: c.todo}) (kReady.todo _) reads
    (Eof.last_args_exec a finalState count consumed) rfl rfl kReady.bounded kReady.credit (by
      simp [finalState,Eof.emitted,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have uReads : Inputs u env' := inputs_of_agrees uAgree (by
    simp [env',Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨v,second,vReady,vEffect,vAgree⟩ := Eof.scalar
    (c := {u with todo := .stmt Eof.lastCall :: c.todo}) (uReady.todo _) uReads (Eof.last_col_exec env')
    rfl rfl uReady.bounded uReady.credit (by
      simp [finalState,Eof.emitted,env',Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs v [("$callArgument331",u32 9),("$callArgument332",u64 a.n),
      ("$callArgument333",u64 a.n),("$callArgument334",u64 1)] :=
    inputs_of_agrees vAgree (by simp [env',CoreRules.Symbolic.read,Option.toExcept])
  have loopGroup : CoreRules.Checked lexerS3 a (.seq Eof.dedents Eof.eofKind)
      {q with todo := .stmt Eof.last :: c.todo} .normal [] k := CoreRules.checked_seq loopChecked kindChecked
  have group : CoreRules.Checked lexerS3 a (.seq Eof.cursorSetup (.seq Eof.dedents Eof.eofKind))
      {p with todo := .stmt Eof.last :: c.todo} .normal [] k := CoreRules.checked_seq cursorChecked loopGroup
  have path0 := checked_seq_left_steps (c := c) leadChecked
  have pTodo : p.todo = .stmt Eof.tail :: c.todo := by cases leadChecked.segment; assumption
  have path1 := checked_seq_left_steps (c := {p with todo := c.todo}) (right := Eof.last) group
  have path1' : Steps lexerS3 (1+group.count) p k := by
    have shape : Eof.tail = .seq (.seq Eof.cursorSetup (.seq Eof.dedents Eof.eofKind)) Eof.last := rfl
    change Steps lexerS3 (1+group.count) {p with todo := .stmt Eof.tail :: c.todo} k at path1
    rw [Split.restore_todo pTodo] at path1
    exact path1
  have kTodo : k.todo = .stmt Eof.last :: c.todo := by cases kindChecked.segment; assumption
  have path2 := checked_seq_left_steps (c := {k with todo := c.todo}) (right := .seq Eof.lastCol Eof.lastCall) first
  have path2' : Steps lexerS3 (1+first.count) k u := by
    simpa only [←Eof.last_shape,←kTodo] using path2
  have uTodo : u.todo = .stmt (.seq Eof.lastCol Eof.lastCall) :: c.todo := by cases first.segment; assumption
  have path3 := checked_seq_left_steps (c := {u with todo := c.todo}) (right := Eof.lastCall) second
  have path3' : Steps lexerS3 (1+second.count) u v := by simpa only [←uTodo] using path3
  have vTodo : v.todo = .stmt Eof.lastCall :: c.todo := by cases second.segment; assumption
  have complete : Steps lexerS3 ((1+leadChecked.count)+((1+group.count)+((1+first.count)+(1+second.count)))) {c with todo := .stmt Eof.success :: c.todo} v := by
    change Steps lexerS3 _ {c with todo := .stmt (.seq Eof.lead Eof.tail) :: c.todo} v
    exact path0.trans (path1'.trans (path2'.trans path3'))
  have space : 1 ≤ count := ready.stack.1
  have enabled' : finalState.nref = 0 := enabled
  have covered : ∀ addr, TokenRange a finalState.ntok (if finalState.nref = 0 then 1 else 0) addr → rootWrites a addr := by
    intro addr wrote
    apply Or.inl
    apply token_subrange (first := 0) (Nat.zero_le _) _ addr wrote
    have credit := vReady.credit.1
    simpa only [finalState,Eof.emitted,lineState,enabled,ite_true,Nat.zero_add] using credit
  have frame : v.frame = c.frame := vEffect.1.trans (uEffect.1.trans (kEffect.1.trans (rEffect.1.trans (qEffect.1.trans pEffect.1))))
  refine ⟨v,_,complete,frame,⟨c.todo,vTodo⟩,⟨finalState,9,a.n,a.n,1,1,"$callArgument331","$callArgument332","$callArgument333","$callArgument334",
    vReady.bounded,vReady.current.2.2.2.2.2.1,vReady.credit,by decide,Nat.le_refl _,Nat.le_refl _,Nat.le_refl _,by omega,
    (fun _ => Nat.le_refl _),vReady.current.2.2.2.2.1.append.1,?_,?_,?_,?_,?_,covered⟩⟩
  · exact arguments ("$callArgument331",u32 9) (by simp)
  · exact arguments ("$callArgument332",u64 a.n) (by simp)
  · exact arguments ("$callArgument333",u64 a.n) (by simp)
  · exact arguments ("$callArgument334",u64 1) (by simp)
  · exact ⟨⟨"lexer.lsr",325,5,[]⟩,c.todo,[.stmt returnSetup],by simpa only [Eof.last_call_shape,EmitParent.stem] using vTodo,todo,by simp⟩

#print axioms root_eof_enabled_checkpoint
end S4Shape.Callee
