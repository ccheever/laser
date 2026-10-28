import S6.ScanLine.NumberStart
import S6.ScanLine.NumberOverflow

/-!
[inferred] The selected decimal arm pairs all three scans, exponent acceptance,
the assumed overflow call, refusal 3 and kind 2. Every shared observation is
retained; no per-branch execution history is introduced.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete decimal selected-arm composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
attribute [local simp] ScanDecimal.stableKeep Scan.scanKeep

def numberWrites : List String := numberPrivate++["kind"]

theorem decimal_tail_shape : decimal = numberPrefix ++
    [numberOverflowStmt,.set (.local "kind") (.num .u32 2)] := rfl

theorem number_arm_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (pos finish : Nat)
    (src : Source a c) (pool : Pool a c) (live : LiveFrame scanLineFn c)
    (inputs : Inputs c (ScanDecimal.numberEnv pos pos finish))
    (header : CursorScope a s pos finish)
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size pos))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : pos < finish) (bound : finish ≤ a.n) (digit : digitByte (byteAt a c.state.mem pos) = true) :
    ∃ (refuse : Bool) (t : Config) (final : Scope) (next : Nat),
      Checked lexerS3 a ScanDecimal.arm c (if refuse then .returned else .normal) (if refuse then [u32 3] else []) t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram decimal s (overflowSourceFlow refuse) final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧ CursorScope a final next finish ∧
      pos < next ∧ next ≤ finish ∧ Inputs t (ScanDecimal.numberEnv pos next finish) ∧
      LiveFrame scanLineFn t ∧ Source a t ∧ Pool a t ∧
      (refuse = false → t.frame.read t.state "kind@1773" = .ok (u32 2) ∧
        machineRead final.context final.loans "kind" = .ok (Val.nat .u32 2)) ∧ LocalEffect numberWrites s final := by
  let initial := {c with todo := .stmt ScanDecimal.arm::c.todo}
  obtain ⟨n,routed,startPath,nTodo,sourceStart,nHeader,sourceEffect,nShared,nReads,sourceFlag,progress,upper,slice⟩ :=
    number_start_joint callees a c s pos finish src live inputs header shared inside bound digit
  let next := numberEnd a c.state.mem pos finish
  let flag := numberFlag a c.state.mem pos finish
  have startData := startPath
  obtain ⟨_,_,_,_,nFrame,_,nEffect⟩ := startData
  have nSrc := read_path_source startPath src
  have nPool := pool_of_same_bytes pool nFrame nEffect.1.2.1 nEffect.1.2.2.1
  have nLive := read_path_live startPath (Split.live_todo live _)
  have nKnown : Inputs n (ScanDecimal.numberEnv pos next finish) := fun nv hm => nReads nv (List.mem_append_left _ hm)
  have nFlag : Inputs n [("exponent@2293",.bool flag)] := by
    intro nv hm
    have same := List.mem_singleton.mp hm
    subst nv
    exact nReads ("exponent@2293",.bool flag) (by simp [flag])
  have routedBegin := (sourceEffect.machineRead (by simp [numberPrivate] : "begin" ∉ numberPrivate)).trans beginRead
  have routedShared : SharedStateAgree scanLineFn n.frame n.state routed.context := by rw [nFrame]; exact nShared
  let overflowBase := {n with todo := .stmt ScanDecimal.kind::c.todo}
  obtain ⟨refuse,o,overflow,oFrame,oCallers,oEffect,sourceOverflow,oShared,oKnown,oLive,oSrc,oPool⟩ :=
    number_overflow_joint callees a overflowBase routed pos next finish flag nSrc nPool (Split.live_todo nLive _)
      nKnown nFlag slice nHeader routedBegin sourceFlag routedShared
  have overflowPath : AllocReadPath lexerS3 a Scan.scanReadonly n o := by
    have path := Checked.allocReadPath overflow oFrame oEffect
    change AllocReadPath lexerS3 a Scan.scanReadonly
      {n with todo := .stmt ScanDecimal.overflow::.stmt ScanDecimal.kind::c.todo} o at path
    rwa [Split.restore_todo nTodo] at path
  have beginning := (read_path_alloc startPath (fun _ hm => List.mem_append_left _ hm)).trans overflowPath
  have finishResult (refuse : Bool) (t : Config) (final : Scope)
      (path : AllocReadPath lexerS3 a Scan.scanReadonly initial t)
      (checked : Checked lexerS3 a ScanDecimal.arm c (if refuse then .returned else .normal) (if refuse then [u32 3] else []) t)
      (source : Prefix fullLayouts fullProgram decimal s (overflowSourceFlow refuse) final)
      (finalHeader : CursorScope a final next finish)
      (state : SharedStateAgree scanLineFn c.frame t.state final.context)
      (known : Inputs t (ScanDecimal.numberEnv pos next finish))
      (kind : refuse = false → t.frame.read t.state "kind@1773" = .ok (u32 2) ∧
        machineRead final.context final.loans "kind" = .ok (Val.nat .u32 2))
      (scopeEffect : LocalEffect numberWrites s final) :
      ∃ (refuse : Bool) (t : Config) (final : Scope) (next : Nat),
        Checked lexerS3 a ScanDecimal.arm c (if refuse then .returned else .normal) (if refuse then [u32 3] else []) t ∧
        t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
        Prefix fullLayouts fullProgram decimal s (overflowSourceFlow refuse) final ∧
        SharedStateAgree scanLineFn c.frame t.state final.context ∧ CursorScope a final next finish ∧
        pos < next ∧ next ≤ finish ∧ Inputs t (ScanDecimal.numberEnv pos next finish) ∧
        LiveFrame scanLineFn t ∧ Source a t ∧ Pool a t ∧
        (refuse = false → t.frame.read t.state "kind@1773" = .ok (u32 2) ∧
          machineRead final.context final.loans "kind" = .ok (Val.nat .u32 2)) ∧ LocalEffect numberWrites s final := by
    have data := path
    obtain ⟨_,_,_,_,frame,callers,effect⟩ := data
    exact ⟨refuse,t,final,next,checked,frame,callers,effect,source,state,finalHeader,progress,upper,known,
      alloc_path_live path (Split.live_todo live _),alloc_path_source path src,alloc_path_pool path pool,kind,scopeEffect⟩
  cases refuse with
  | true =>
    have pending := overflow.segment
    cases pending with
    | returned _ todo _ evaluated =>
      have checked := alloc_checked_return beginning todo evaluated
      have source : Prefix fullLayouts fullProgram decimal s (overflowSourceFlow true) routed := by
        rw [decimal_tail_shape]
        exact sourceStart.append (Prefix.append_exit sourceOverflow (by intro h; cases h))
      have state : SharedStateAgree scanLineFn c.frame o.state routed.context := by
        simpa only [overflowBase,nFrame,initial] using oShared
      exact finishResult true o routed beginning checked source nHeader state oKnown (by intro h; cases h)
        (sourceEffect.widen (fun _ member => List.mem_append_left _ member))
  | false =>
    have oTodo : o.todo = .stmt ScanDecimal.kind::c.todo := by cases overflow.segment <;> assumption
    have kindRun : ScanDecimal.stableExec a o.state.mem [] ScanDecimal.kind =
        .ok ([("kind@1773",u32 2),("$assignmentRhs207",u32 2)],.normal) := by
      change Hoare.Symbolic.execControl _ _ _ _ _ _ = _
      number_cert
    obtain ⟨t,kindPath,_,_,todo,agree⟩ := finite_read_stage oLive oSrc oTodo
      (by intro nv hm; cases hm) kindRun
    have path := beginning.trans (stable_alloc kindPath)
    have sourceKind : Prefix fullLayouts fullProgram [.set (.local "kind") (.num .u32 2)] routed .normal
        (put routed "kind" (Val.nat .u32 2)) :=
      Prefix.setLocal nHeader.caller.kind (ExprPath.num (by decide)) Prefix.nil
    have source : Prefix fullLayouts fullProgram decimal s (overflowSourceFlow false) (put routed "kind" (Val.nat .u32 2)) := by
      rw [decimal_tail_shape]
      exact sourceStart.append (sourceOverflow.append sourceKind)
    have finalHeader := nHeader.put_aux (name := "kind") (value := Val.nat .u32 2) (by decide) (by decide) (by decide)
    have state : SharedStateAgree scanLineFn c.frame t.state (put routed "kind" (Val.nat .u32 2)).context := by
      have old : SharedStateAgree scanLineFn c.frame o.state routed.context := by
        simpa only [overflowBase,nFrame,initial] using oShared
      have sameFrame : o.frame = c.frame := oFrame.trans nFrame
      have atO : SharedStateAgree scanLineFn o.frame o.state (put routed "kind" (Val.nat .u32 2)).context := by
        rw [sameFrame]
        exact shared_set_local (n := "kind") old (by decide) (by decide)
      simpa only [sameFrame] using read_path_shared (c := o) kindPath
        (fun _ hm => List.mem_append_left _ (List.mem_append_left _ hm)) atO
    have known := read_path_inputs kindPath oKnown number_env_kept
    have finalKind : machineRead (put routed "kind" (Val.nat .u32 2)).context (put routed "kind" (Val.nat .u32 2)).loans "kind" =
        .ok (Val.nat .u32 2) := read_put_scalar (Bool.or_eq_false_iff.mp nHeader.caller.kind).2
    exact finishResult false t _ path (alloc_checked_normal path todo) source finalHeader state known
      (by intro _; exact ⟨agree _ _ (by simp [Hoare.Symbolic.read,List.find?,Option.toExcept]),finalKind⟩)
      ((sourceEffect.widen (fun _ member => List.mem_append_left _ member)).trans (LocalEffect.put (by simp [numberWrites])))

#print axioms number_arm_joint
end S6.ScanLine
