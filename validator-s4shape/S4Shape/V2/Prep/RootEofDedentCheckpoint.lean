import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.EofScalar

-- @ref LLP 0002.003#118-s4-the-route — construct the original emit admission at each checked EOF dedent iteration from S3's remaining-debt invariant.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {s : LexState} {count consumed i : Nat}

 theorem root_eof_dedent_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (ready : Eof.Ready a c s count consumed (count-i+1))
    (reads : Inputs c (Eof.loopEnv a s count consumed i))
    (enabled : s.nref = 0) (lower : 1 ≤ i) (inside : i < count)
    (pending : c.todo = .stmt Eof.loopBody :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      EmitSiteFacts .root a entry p (rootWrites a) := by
  let rest1 : Stmt := .seq Eof.argCol (.seq Eof.call Eof.increment)
  let argsEnv := [("$callArgument329",u64 a.n),("$callArgument328",u64 a.n),("$callArgument327",u32 8)] ++
    Eof.loopEnv a s count consumed i
  let base := {c with todo := tail}
  obtain ⟨p,first,pReady,pEffect,pAgree,pAllocation⟩ := eof_scalar_no_allocation
    (c := {base with todo := .stmt rest1 :: tail}) (ready.todo _) reads (Eof.args_exec a s count consumed i)
    rfl rfl ready.bounded ready.credit (by
      simp [argsEnv,Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  let rest2 : Stmt := .seq Eof.call Eof.increment
  have pReads : Inputs p argsEnv := inputs_of_agrees pAgree (by
    simp [argsEnv,Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,second,qReady,qEffect,qAgree,qAllocation⟩ := eof_scalar_no_allocation
    (c := {p with todo := .stmt rest2 :: tail}) (pReady.todo _) pReads (Eof.col_exec argsEnv)
    rfl rfl pReady.bounded pReady.credit (by
      simp [argsEnv,Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs q [("$callArgument327",u32 8),("$callArgument328",u64 a.n),
      ("$callArgument329",u64 a.n),("$callArgument330",u64 1)] :=
    inputs_of_agrees qAgree (by simp [argsEnv,CoreRules.Symbolic.read,Option.toExcept])
  have cShape : c.todo = .stmt (.seq Eof.args rest1) :: tail := by simpa only [Eof.body_shape] using pending
  have firstStep := source_seq_step cShape
  have pTodo : p.todo = .stmt rest1 :: tail := by cases first.segment; assumption
  have secondStep := source_seq_step pTodo
  have qTodo : q.todo = .stmt rest2 :: tail := by cases second.segment; assumption
  have thirdStep := source_seq_step qTodo
  let target := {q with todo := .stmt Eof.call :: .stmt Eof.increment :: tail}
  have path := (Steps.single firstStep).trans (first.segment.path.trans
    ((Steps.single secondStep).trans (second.segment.path.trans (Steps.single thirdStep))))
  have frame : target.frame = c.frame := qEffect.1.trans pEffect.1
  have policy := root_source_policy pre (reached.trans path) (frame.trans same)
  have todo : target.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument327"),
      .value (.local "$callArgument328"),.value (.local "$callArgument329"),.value (.local "$callArgument330"),
      .inout (LexState.names "s@5117")] ⟨"lexer.lsr",323,7,[]⟩) :: .stmt Eof.increment :: tail := by
    simp only [target,Eof.call_shape,LexState.names]
  obtain ⟨_,suffix,nonempty,restEq⟩ := policy _ _ _ _ _ todo
  have covered : ∀ addr, TokenRange a s.ntok (if s.nref = 0 then 1 else 0) addr → rootWrites a addr := by
    intro addr wrote
    apply Or.inl
    apply token_subrange (first := 0) (Nat.zero_le _) _ addr wrote
    have credit := qReady.credit.1
    simp only [enabled,ite_true,Nat.zero_add]
    omega
  refine ⟨target,_,path,frame,qAllocation.trans pAllocation,⟨s,8,a.n,a.n,1,count-i+1,"$callArgument327","$callArgument328","$callArgument329","$callArgument330",
    qReady.bounded,qReady.current.2.2.2.2.2.1,qReady.credit,by decide,Nat.le_refl _,Nat.le_refl _,Nat.le_refl _,by omega,
    (fun _ => by omega),qReady.current.2.2.2.2.1.append.1,?_,?_,?_,?_,?_,covered⟩⟩
  · exact arguments ("$callArgument327",u32 8) (by simp)
  · exact arguments ("$callArgument328",u64 a.n) (by simp)
  · exact arguments ("$callArgument329",u64 a.n) (by simp)
  · exact arguments ("$callArgument330",u64 1) (by simp)
  · exact ⟨⟨"lexer.lsr",323,7,[]⟩,_,suffix,todo,restEq,nonempty⟩

#print axioms root_eof_dedent_checkpoint
end S4Shape.Callee
