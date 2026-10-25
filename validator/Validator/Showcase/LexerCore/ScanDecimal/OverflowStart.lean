import Validator.Showcase.LexerCore.ScanDecimal.OverflowSyntax

/-!
[inferred] The accepted-exponent branch reaches the actual helper call after
executing its flag and argument setup. No helper precondition is assumed here.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — real overflow-call ingress.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local simp] stableKeep Scan.scanKeep

 theorem overflow_to_call (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish begin cursor available : Nat) (tail : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (known : Inputs c (tokenEnv begin cursor finish initial.base))
    (exponentRead : Inputs c [("exponent@2293",.bool true)])
    (pending : c.todo = .stmt overflow :: tail) :
    ∃ t, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (tokenEnv begin cursor finish initial.base) ∧ t.state.mem = c.state.mem ∧
      Inputs t [(Scan.numberSite.firstArgument,u64 begin),(Scan.numberSite.lastArgument,u64 cursor)] ∧
      t.todo = .stmt Scan.numberStatement :: .stmt overflowCopy ::
        .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip :: tail := by
  let branches : List Task := .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip :: tail
  let entry := {c with todo := .stmt overflowPrep :: branches}
  have enter : ScanSplit.Path a initial start finish c entry := Split.Path.todoStep a live (by
    rw [←Split.restore_todo pending]; rfl)
  let first := {c with todo := .stmt overflowFirst :: .stmt (.seq overflowSecond overflowLook) :: branches}
  have firstPath : ScanSplit.Path a initial start finish entry first := split_seq (Split.live_todo live _) rfl
  have firstRun : stableExec a c.state.mem [("exponent@2293",.bool true)] overflowFirst =
      .ok ([("$shortCircuitLeft202",.bool true),("exponent@2293",.bool true)],.normal) := by
    change execControl _ _ _ _ _ _ = _; number_cert
  obtain ⟨u,upath,uLive,uInv,uTodo,uFrame,uEffect,uAgree⟩ := stable_stage a first initial current
    start finish cursor available (Split.live_todo live _) inv rfl exponentRead firstRun
  have uKnown := preserved_inputs uFrame uEffect known token_stable_names
  let second := {u with todo := .stmt overflowSecond :: .stmt overflowLook :: branches}
  have secondPath : ScanSplit.Path a initial start finish u second := split_seq uLive uTodo
  have leftInput : Inputs second [("$shortCircuitLeft202",.bool true)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact uAgree _ _ (by simp [Symbolic.read,Option.toExcept])
  have secondRun : stableExec a u.state.mem [("$shortCircuitLeft202",.bool true)] overflowSecond =
      .ok ([("$shortCircuitResult203",.bool true),("$shortCircuitLeft202",.bool true)],.normal) := by
    change execControl _ _ _ _ _ _ = _; number_cert
  obtain ⟨v,vpath,vLive,vInv,vTodo,vFrame,vEffect,vAgree⟩ := stable_stage a second initial current
    start finish cursor available (Split.live_todo uLive _) uInv rfl leftInput secondRun
  have vKnown := preserved_inputs vFrame vEffect uKnown token_stable_names
  let lookEntry := {v with todo := .stmt .skip :: .branch (.local "$shortCircuitLeft202") overflowCallArm .skip :: branches}
  have lookPath : ScanSplit.Path a initial start finish v lookEntry := Split.Path.todoStep a vLive (by
    rw [←Split.restore_todo vTodo]; rfl)
  let lookBranch := {v with todo := .branch (.local "$shortCircuitLeft202") overflowCallArm .skip :: branches}
  have skipPath : ScanSplit.Path a initial start finish lookEntry lookBranch :=
    Split.Path.todoStep a (Split.live_todo vLive _) rfl
  let callEntry := {v with todo := .stmt overflowCallArm :: branches}
  have leftRead : v.frame.read v.state "$shortCircuitLeft202" = .ok (.bool true) :=
    vAgree _ _ (by simp [Symbolic.read,List.find?,Option.toExcept])
  have branchPath : ScanSplit.Path a initial start finish lookBranch callEntry :=
    Split.Path.todoStep a (Split.live_todo vLive _) (by
      simp [step,perform,evalBool,FragmentV1.eval,Value.asBool,leftRead,Bind.bind,Except.bind,Pure.pure,Except.pure,callEntry,lookBranch])
  let argsEntry := {v with todo := .stmt overflowArgs :: .stmt (.seq Scan.numberStatement overflowCopy) :: branches}
  have argsPath : ScanSplit.Path a initial start finish callEntry argsEntry := split_seq (Split.live_todo vLive _) rfl
  have argInputs : Inputs argsEntry (numberEnv begin cursor finish) := fun nv member =>
    vKnown nv (List.mem_append_left _ member)
  have argsRun : stableExec a v.state.mem (numberEnv begin cursor finish) overflowArgs =
      .ok (("$callArgument205",u64 cursor)::("$callArgument204",u64 begin)::numberEnv begin cursor finish,.normal) := by
    change execControl _ _ _ _ _ _ = _; number_cert
  obtain ⟨w,wpath,wLive,wInv,wTodo,wFrame,wEffect,wAgree⟩ := stable_stage a argsEntry initial current
    start finish cursor available (Split.live_todo vLive _) vInv rfl argInputs argsRun
  have wKnown := preserved_inputs wFrame wEffect vKnown token_stable_names
  let target := {w with todo := .stmt Scan.numberStatement :: .stmt overflowCopy :: branches}
  have endPath : ScanSplit.Path a initial start finish w target := split_seq wLive wTodo
  refine ⟨target,enter.trans (firstPath.trans (upath.trans (secondPath.trans (vpath.trans
    (lookPath.trans (skipPath.trans (branchPath.trans (argsPath.trans (wpath.trans endPath))))))))),
    Split.live_todo wLive _,wInv,wKnown,wEffect.1.2.1.trans (vEffect.1.2.1.trans uEffect.1.2.1),?_,rfl⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact wAgree _ _ (by simp [Scan.numberSite,Symbolic.read,List.find?,Option.toExcept])
  · exact wAgree _ _ (by simp [Scan.numberSite,Symbolic.read,List.find?,Option.toExcept])

#print axioms overflow_to_call
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
