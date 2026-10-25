import Validator.Showcase.LexerCore.RootEof.Code

/-!
[inferred] Finite scalar and emit steps of EOF retain the explicit resources;
only an actual helper summary spends one token slot.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose checked EOF execution.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c t : Config} {s next : LexState}
  {count consumed available nextAvailable : Nat} {stmt : Stmt} {env env' : Symbolic.Env}

theorem checked_path (checked : Checked lexerS3 a stmt c .normal [] t)
    (effect : Effect LaserFragment.fn_935 c t (rootWrites a)) :
    Path a { c with todo := .stmt stmt :: c.todo } t :=
  ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect⟩

theorem scalar (ready : Ready a c s count consumed available) (reads : Inputs c env)
    (executed : Symbolic.exec LaserFragment.fn_935.locals
      (LaserFragment.fn_935.params.flatMap paramNames) Symbolic.noLengths env stmt = .ok (env',none))
    (ntok : next.ntok = s.ntok) (nref : next.nref = s.nref)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable)
    (lookups : ∀ nv ∈ inputs a next count consumed, Symbolic.read env' nv.1 = .ok nv.2) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧ Ready a t next count consumed nextAvailable ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Symbolic.Agrees t.frame t.state env' := by
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a stmt c
    ready.live.shape ready.live.distinct (agrees_of_inputs reads)
    (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  exact ⟨t,checked,ready.local frame callers effect ntok nref bounded credit (inputs_of_agrees agree lookups),
    (effect_of_local ready.live frame callers effect).weaken (fun _ h => h.elim),agree⟩

theorem emit (helpers : HelperSummaries a) (ready : Ready a c s count consumed available)
    (arg0 arg1 arg2 arg3 : Name) (site : Site) (kind : Nat)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 a.n),(arg2,u64 a.n),(arg3,u64 1)])
    (kindBound : kind ≤ 41) (enabled : s.nref = 0) (space : 1 ≤ available) :
    ∃ t, Checked lexerS3 a (.call [] "emit" [.buffer "toks",.value (.local arg0),
      .value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Ready a t { s with ntok := s.ntok+1 } count consumed (available-1) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) := by
  obtain ⟨slots,bundle⟩ := EofEmit.root_state_bundle ready.live
  have stateReads := ready.current.2.2.2.2.1.append.1
  obtain ⟨t,checked,live,frame,callers,afterInputs,afterPrefix,afterCredit,record,stopped,state,effect⟩ :=
    EofEmit.emit_call_checked a helpers c slots s arg0 arg1 arg2 arg3 site kind a.n a.n 1 available
      ready.live bundle stateReads arguments (root_tokens ready.current.1) ready.bounded
      ready.current.2.2.2.2.2.1 ready.credit kindBound (Nat.le_refl _) (Nat.le_refl _)
      (Nat.le_refl _) (by omega) (fun _ => space)
  have used : (if s.nref = 0 then 1 else 0) = 1 := if_pos enabled
  simp only [used] at checked afterInputs afterPrefix afterCredit effect
  obtain ⟨callerEffect,sameReads⟩ := EofEmit.emit_effect_restored a c t stopped slots s kind a.n a.n 1 1
    ready.live bundle stateReads afterInputs frame callers state effect
  have room : s.ntok+1 ≤ a.tokenCapacity := afterPrefix.1
  have refs := refusal_of_token_effect ready.current.1.1.1 callerEffect room ready.current.2.2.2.2.2.2
  have stack := stack_of_token_effect ready.current.1.1.1 callerEffect room ready.stack
  have extraReads : Inputs t [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] := by
    intro nv member
    have ne : nv.1 ≠ "s@5117.ntok" := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp
    rw [sameReads nv.1 ne]
    exact ready.current.2.2.2.2.1 nv (List.mem_append_right _ member)
  have consumedRead : Inputs t [("consumed@5293",u64 consumed)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    rw [sameReads "consumed@5293" (by decide)]
    exact ready.consumedRead ("consumed@5293",u64 consumed) (by simp)
  have afterReady : Ready a t { s with ntok := s.ntok+1 } count consumed (available-1) :=
    ⟨⟨⟨context_of_immutable ready.current.1.1 frame callerEffect.2.2.2.2.2.1 checked.immutable,
      frame ▸ ready.current.1.2⟩,live,callers.trans ready.current.2.2.1,
      ⟨afterPrefix.1,ready.bounded.2⟩,afterInputs.join extraReads,afterPrefix,refs⟩,
      stack,consumedRead,afterCredit⟩
  have rootEffect : Effect LaserFragment.fn_935 c t (rootWrites a) := by
    rcases callerEffect with ⟨frame,callers,grows,fresh,bytes,init,cells,params,trace⟩
    have plain : Effect LaserFragment.fn_935 c t (TokenRange a s.ntok 1) := by
      refine ⟨frame,callers,grows,fresh,bytes,init,cells,?_,trace⟩
      intro name member _
      exact params name member (by
        simp [LaserFragment.fn_935,paramNames] at member
        rcases member with rfl | rfl <;> simp)
    apply plain.weaken
    intro addr wrote
    apply Or.inl
    have bound := afterCredit.1
    simp only [TokenRange,ByteRange] at wrote ⊢
    omega
  exact ⟨t,checked,afterReady,rootEffect,sameReads⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
