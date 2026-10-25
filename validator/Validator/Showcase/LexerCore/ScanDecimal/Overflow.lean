import Validator.Showcase.LexerCore.ScanDecimal.OverflowStart

/-!
[inferred] Compose the existing number_overflows summary at its proven syntax
boundary. Overflow stops at the real return; finite numbers reach kind setup.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — overflow refusal and successful continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local simp] stableKeep Scan.scanKeep

 theorem overflow_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish begin cursor available : Nat) (flag : Bool) (tail : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (known : Inputs c (tokenEnv begin cursor finish initial.base))
    (flagRead : Inputs c [("exponent@2293",.bool flag)])
    (number : flag = true → NumberSlice a c.state.mem begin cursor)
    (pending : c.todo = .stmt overflow :: tail) :
    ∃ t, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (tokenEnv begin cursor finish initial.base) ∧
      (t.todo = tail ∨ t.todo = .stmt (.ret [.lit (u32 3)]) :: tail) := by
  cases flag with
  | false =>
    have run : stableExec a c.state.mem [("exponent@2293",.bool false)] overflow =
        .ok ([("$shortCircuitResult203",.bool false),("$shortCircuitLeft202",.bool false),
          ("exponent@2293",.bool false)],.normal) := by
      change execControl _ _ _ _ _ _ = _; number_cert
    obtain ⟨t,path,after,tInv,tTodo,tFrame,tEffect,tAgree⟩ := stable_stage a c initial current
      start finish cursor available live inv pending flagRead run
    exact ⟨t,path,after,tInv,preserved_inputs tFrame tEffect known token_stable_names,Or.inl tTodo⟩
  | true =>
    obtain ⟨h,headPath,hLive,hInv,hKnown,hMem,hArgs,hTodo⟩ :=
      overflow_to_call a c initial current start finish begin cursor available tail live inv known flagRead pending
    let branches : List Task := .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip :: tail
    let callBase := {h with todo := .stmt overflowCopy :: branches}
    have numberAtCall : NumberSlice a callBase.state.mem begin cursor := by
      change NumberSlice a h.state.mem begin cursor
      rw [hMem]
      exact number rfl
    obtain ⟨u,result,checked,uLive,uInv,uEffect,resultRead,reads⟩ := Scan.number_preserves_scan a helpers
      callBase initial current start finish cursor available begin cursor (Split.live_todo hLive _) hInv hArgs numberAtCall
    have callPath : ScanSplit.Path a initial start finish h u := by
      refine ⟨checked.count,?_,?_,checked.immutable,?_⟩
      · have path := checked.segment.path
        change Steps lexerS3 checked.count {h with todo := .stmt Scan.numberStatement :: .stmt overflowCopy :: branches} u at path
        rwa [Split.restore_todo hTodo] at path
      · have safe := checked.safe
        change AccessSafe lexerS3 a checked.count {h with todo := .stmt Scan.numberStatement :: .stmt overflowCopy :: branches} at safe
        rwa [Split.restore_todo hTodo] at safe
      · exact (uEffect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
    have uTodo : u.todo = .stmt overflowCopy :: branches := by
      cases checked.segment <;> assumption
    have uKnown : Inputs u (tokenEnv begin cursor finish initial.base) := by
      intro nv member
      have different : nv.1 ≠ Scan.numberSite.destination := by
        simp only [tokenEnv,numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl | rfl | rfl) | rfl <;> simp [Scan.numberSite]
      rw [reads nv.1 different]
      exact hKnown nv member
    have copyInput : Inputs u [("$callResult206",.bool result)] := by
      intro nv member; have eq := List.mem_singleton.mp member; subst nv
      exact resultRead
    have copyRun : stableExec a u.state.mem [("$callResult206",.bool result)] overflowCopy =
        .ok ([("$shortCircuitResult203",.bool result),("$callResult206",.bool result)],.normal) := by
      change execControl _ _ _ _ _ _ = _; number_cert
    obtain ⟨v,copyPath,vLive,vInv,vTodo,vFrame,vEffect,vAgree⟩ := stable_stage a u initial current
      start finish cursor available uLive uInv uTodo copyInput copyRun
    have vKnown := preserved_inputs vFrame vEffect uKnown token_stable_names
    have vRead : v.frame.read v.state "$shortCircuitResult203" = .ok (.bool result) :=
      vAgree _ _ (by simp [Symbolic.read,Option.toExcept])
    let selected := {v with todo := .stmt (if result then .ret [.lit (u32 3)] else .skip) :: tail}
    have selectPath : ScanSplit.Path a initial start finish v selected := Split.Path.todoStep a vLive (by
      simp [step,perform,vTodo,branches,evalBool,FragmentV1.eval,Value.asBool,vRead,
        Bind.bind,Except.bind,Pure.pure,Except.pure,selected])
    have prefixPath := headPath.trans (callPath.trans (copyPath.trans selectPath))
    cases result with
    | true =>
      exact ⟨selected,prefixPath,Split.live_todo vLive _,vInv,vKnown,Or.inr rfl⟩
    | false =>
      let target := {v with todo := tail}
      have skipPath : ScanSplit.Path a initial start finish selected target :=
        Split.Path.todoStep a (Split.live_todo vLive _) rfl
      exact ⟨target,prefixPath.trans skipPath,Split.live_todo vLive _,vInv,vKnown,Or.inl rfl⟩

#print axioms overflow_path
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
