import S6.ScanLine.NumberHead
import S6.ScanLine.NumberCall
import S6.ScanLine.AllocIR

/-!
[inferred] The overflow branch composes the actual call, source short circuit,
copy and refusal. Both exits preserve every State field and bad_col.
-- @ref LLP 0002.003.001#8-the-s6-pilot — close the numeric overflow boundary under Callees.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanDecimal
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
attribute [local simp] stableKeep Scan.scanKeep

def overflowSourceFlow (refuse : Bool) : Surface.Flow :=
  if refuse then .returned (Val.nat .u32 3) else .normal

theorem overflow_source (test : ExprPath fullLayouts fullProgram
    (.binary .andThen (.var "exponent") (.call "number_overflows" [.var "b",.var "begin",.var "i"])) s (.bool refuse) s) :
    Prefix fullLayouts fullProgram [numberOverflowStmt] s (overflowSourceFlow refuse) s := by
  rw [number_overflow_shape]
  cases refuse
  · exact Prefix.branch test Prefix.nil
  · exact Prefix.branch test (Prefix.earlyReturn (ExprPath.num (by decide)))

theorem stable_alloc (path : CoreRules.ReadPath lexerS3 a stableKeep c t) : AllocReadPath lexerS3 a Scan.scanReadonly c t :=
  read_path_alloc path (fun _ member => List.mem_append_left _ (List.mem_append_left _ member))

theorem number_overflow_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (begin cursor finish : Nat) (flag : Bool) (src : Source a c) (pool : Pool a c) (live : LiveFrame scanLineFn c)
    (known : Inputs c (numberEnv begin cursor finish)) (flagRead : Inputs c [("exponent@2293",.bool flag)])
    (number : flag = true → NumberSlice a c.state.mem begin cursor)
    (header : CursorScope a s cursor finish)
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size begin))
    (sourceFlag : machineRead s.context s.loans "exponent" = .ok (.bool flag))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ (refuse : Bool) (t : Config),
      Checked lexerS3 a overflow c (if refuse then .returned else .normal) (if refuse then [u32 3] else []) t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram [numberOverflowStmt] s (overflowSourceFlow refuse) s ∧
      SharedStateAgree scanLineFn c.frame t.state s.context ∧ Inputs t (numberEnv begin cursor finish) ∧
      LiveFrame scanLineFn t ∧ Source a t ∧ Pool a t := by
  let initial := {c with todo := .stmt overflow::c.todo}
  have finishResult (refuse : Bool) (t : Config)
      (path : AllocReadPath lexerS3 a Scan.scanReadonly initial t)
      (checked : Checked lexerS3 a overflow c (if refuse then .returned else .normal) (if refuse then [u32 3] else []) t)
      (source : Prefix fullLayouts fullProgram [numberOverflowStmt] s (overflowSourceFlow refuse) s)
      (inputs : Inputs t (numberEnv begin cursor finish)) :
      ∃ (refuse : Bool) (t : Config),
        Checked lexerS3 a overflow c (if refuse then .returned else .normal) (if refuse then [u32 3] else []) t ∧
        t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
        Prefix fullLayouts fullProgram [numberOverflowStmt] s (overflowSourceFlow refuse) s ∧
        SharedStateAgree scanLineFn c.frame t.state s.context ∧ Inputs t (numberEnv begin cursor finish) ∧
        LiveFrame scanLineFn t ∧ Source a t ∧ Pool a t := by
    have data := path
    obtain ⟨_,_,_,_,frame,callers,effect⟩ := data
    exact ⟨refuse,t,checked,frame,callers,effect,source,shared_alloc_read_effect shared effect,inputs,
      alloc_path_live path (Split.live_todo live _),alloc_path_source path src,alloc_path_pool path pool⟩
  cases flag with
  | false =>
    have run : stableExec a c.state.mem [("exponent@2293",.bool false)] overflow =
        .ok ([("$shortCircuitResult203",.bool false),("$shortCircuitLeft202",.bool false),
          ("exponent@2293",.bool false)],.normal) := by
      change Hoare.Symbolic.execControl _ _ _ _ _ _ = _
      number_cert
    obtain ⟨t,path,_,_,todo,_⟩ := finite_read_stage (c := initial) (Split.live_todo live _) src rfl flagRead run
    have source : Prefix fullLayouts fullProgram [numberOverflowStmt] s (overflowSourceFlow false) s :=
      overflow_source (ExprPath.shortStop (ExprPath.var sourceFlag) (Or.inl rfl) rfl)
    exact finishResult false t (stable_alloc path) (alloc_checked_normal (stable_alloc path) todo) source
      (read_path_inputs path known number_env_kept)
  | true =>
    obtain ⟨h,headPath,hLive,hSrc,hKnown,hArgs,hTodo⟩ := number_overflow_head a initial begin cursor finish c.todo
      (Split.live_todo live _) src known flagRead rfl
    have headData := headPath
    obtain ⟨_,_,_,_,headFrame,_,headEffect⟩ := headData
    have hPool : Pool a h := pool_of_same_bytes pool headFrame headEffect.1.2.1 headEffect.1.2.2.1
    have hNumber : NumberSlice a h.state.mem begin cursor := by rw [headEffect.1.2.1]; exact number rfl
    have hShared : SharedStateAgree scanLineFn h.frame h.state s.context := by
      rw [headFrame]
      exact read_path_shared (c := initial) headPath
        (fun _ member => List.mem_append_left _ (List.mem_append_left _ member)) shared
    let branches : List Task := .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip::c.todo
    let callBase := {h with todo := .stmt overflowCopy::branches}
    obtain ⟨refuse,u,call,callFrame,callers,callEffect,result,sourceCall,_,uLive,uSrc,uPool,other⟩ :=
      number_call_joint callees a callBase s begin cursor finish hSrc hPool (Split.live_todo hLive _)
        hNumber hArgs header beginRead hShared
    have callPath : AllocReadPath lexerS3 a Scan.scanReadonly h u := by
      have path := Checked.allocReadPath call callFrame callEffect
      change AllocReadPath lexerS3 a Scan.scanReadonly
        {h with todo := .stmt Scan.numberStatement::.stmt overflowCopy::branches} u at path
      rwa [Split.restore_todo hTodo] at path
    have uTodo : u.todo = .stmt overflowCopy::branches := by cases call.segment <;> assumption
    have uKnown : Inputs u (numberEnv begin cursor finish) := by
      intro nv member
      have different : nv.1 ≠ Scan.numberSite.destination := by
        simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl <;> simp [Scan.numberSite]
      rw [other nv.1 different]
      exact hKnown nv member
    have copyInput : Inputs u [("$callResult206",.bool refuse)] := by
      intro nv member
      have same := List.mem_singleton.mp member
      subst nv
      exact result
    have copyRun : stableExec a u.state.mem [("$callResult206",.bool refuse)] overflowCopy =
        .ok ([("$shortCircuitResult203",.bool refuse),("$callResult206",.bool refuse)],.normal) := by
      change Hoare.Symbolic.execControl _ _ _ _ _ _ = _
      number_cert
    obtain ⟨v,copyPath,vLive,_,vTodo,vAgree⟩ := finite_read_stage uLive uSrc uTodo copyInput copyRun
    have vKnown := read_path_inputs copyPath uKnown number_env_kept
    have vRead : v.frame.read v.state "$shortCircuitResult203" = .ok (.bool refuse) :=
      vAgree _ _ (by simp [Hoare.Symbolic.read,List.find?,Option.toExcept])
    let selected := {v with todo := .stmt (if refuse then .ret [.lit (u32 3)] else .skip)::c.todo}
    have selectStep : step lexerS3 v = .next selected := by
      simp [step,perform,vTodo,branches,selected,evalBool,Validator.Showcase.FragmentV1.eval,
        Value.asBool,vRead,Bind.bind,Except.bind,Pure.pure,Except.pure]
    have selectPath := AllocReadPath.todoStep lexerS3 a Scan.scanReadonly v selectStep
    have path := (stable_alloc headPath).trans (callPath.trans ((stable_alloc copyPath).trans selectPath))
    have source := overflow_source (ExprPath.shortNext (ExprPath.var sourceFlag) sourceCall (Or.inl rfl) rfl)
    cases refuse with
    | true => exact finishResult true selected path (alloc_checked_return path rfl rfl) source vKnown
    | false =>
      let target := {v with todo := c.todo}
      have lastStep : step lexerS3 selected = .next target := rfl
      have complete := path.trans (AllocReadPath.todoStep lexerS3 a Scan.scanReadonly selected lastStep)
      exact finishResult false target complete (alloc_checked_normal complete rfl) source vKnown

#print axioms number_overflow_joint
end S6.ScanLine
