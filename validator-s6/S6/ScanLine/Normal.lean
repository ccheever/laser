import S6.ScanLine.OuterLoop
import S6.ScanLine.NoFailure

/-!
[inferred] The source entry, mutable cursor binding, complete outer loop and
captured IR return are assembled under precisely the twelve callee pairs.
Every State field and bad_col remain in SharedStateAgree.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete arbitrary-caller scan_line joint.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 16000000

theorem scan_line_normal : Callees → Joint.Normal scanLineFn scanLine ScanLineEntry := by
  intro callees a c entry frameReady contract
  obtain ⟨initial,start,finish,available,scan,inputs,sourceRead,tokensRead,stateRead,startRead,endRead,badRead,
    writableState,writableBad,free,locals,mem,init⟩ := contract
  obtain ⟨actual,stateRead,stateAgree⟩ := stateRead
  have initialFields := fields_of_lookup (context_read_of_machine_read stateRead) stateAgree
  have initialBad := context_read_of_machine_read badRead
  have inoutInput : Inputs c (initial.values "s@1319" ++ [("bad_col@1360",u32 1)]) := by
    intro pair member
    rcases List.mem_append.mp member with state | bad
    · exact inputs pair (List.mem_append_left _ state)
    · exact inputs pair (List.mem_append_right _ (List.mem_append_right [("start@1300",u64 start),("end@1289",u64 finish)] bad))
  have initialShared : SharedStateAgree scanLineFn c.frame c.state entry.context :=
    ⟨mem,init,state_inouts initialFields initialBad inoutInput⟩
  let returnedIR : Validator.Showcase.FragmentV1.Stmt := .ret [.lit (u32 0)]
  let restIR := .stmt returnedIR::c.todo
  let tailIR : Validator.Showcase.FragmentV1.Stmt := .seq (.while Scan.prep Scan.condition Scan.annotation Scan.body) returnedIR
  let initBase := {c with todo := .stmt tailIR::c.todo}
  let initialIR := {initBase with todo := .stmt Scan.initialization::initBase.todo}
  let wholeIR := {c with todo := .stmt scanLineFn.body::c.todo}
  have splitFunction : step lexerS3 wholeIR = .next initialIR := by
    change step lexerS3 {c with todo := .stmt scanLineFn.body::c.todo} = _
    rw [Scan.body_shape]
    rfl
  obtain ⟨p,initialization,frameP,effectP,invP⟩ := Scan.initialization_checked a initBase initial start finish available frameReady scan inputs
  have callersP : p.callers=c.callers := by cases initialization.segment <;> assumption
  have liveP := frameReady.live.local frameP callersP effectP
  have pTodo : p.todo=.stmt tailIR::c.todo := by cases initialization.segment <;> assumption
  let loopIR := {p with todo := .stmt (.while Scan.prep Scan.condition Scan.annotation Scan.body)::restIR}
  have splitTail : step lexerS3 p = .next loopIR := by rw [←Split.restore_todo pTodo]; rfl
  let headIR := {p with todo := ScanSplit.headTasks none restIR}
  have enterLoop : step lexerS3 loopIR = .next headIR := rfl
  have prefixPath : SafePath a wholeIR headIR := (SafePath.todoStep splitFunction).trans
    ((SafePath.of_checked initialization).trans ((SafePath.todoStep splitTail).trans (SafePath.todoStep enterLoop)))
  let initialScope := bind entry "i" true (Val.nat .size start)
  have localEffect : LocalEffect ["i"] entry initialScope := LocalEffect.bind (by simp)
  have fields := fields_local initialFields localEffect (by simp)
  have sourceBad := (localEffect.reads "bad_col" (by simp)).trans initialBad
  have badInput : Inputs p [("bad_col@1360",u32 1)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [frameP]
    exact (show c.frame.read p.state "bad_col@1360" = c.frame.read c.state "bad_col@1360" from
      effectP.2.2.2.2.2 "bad_col@1360" (by simp [scanLineFn,LaserFragment.fn_934,paramNames])).trans
      (inputs ("bad_col@1360",u32 1) (by simp))
  have stateInput : Inputs p (initial.values "s@1319") := by
    intro pair member
    exact invariant_inputs invP pair (List.mem_append_left _ member)
  have shared : SharedStateAgree scanLineFn p.frame p.state initialScope.context :=
    ⟨effectP.2.1.trans mem,effectP.2.2.1.trans init,state_inouts fields sourceBad (stateInput.join badInput)⟩
  have sourceBuffer : machineRead initialScope.context initialScope.loans "b" = .ok (.buffer (sourceBuffer a)) :=
    (read_bind_other (by decide : "b" ≠ "i")).trans sourceRead
  have sourceView : SourceView a initialScope := SourceView.of_shared invP.1 sourceBuffer shared.2.1
  have sourceState : (entry.readonly.contains "s" || entry.loans.contains "s")=false := by
    simp only [writableState,read_loans_free stateRead,Bool.or_self]
  have sourceColumn : (entry.readonly.contains "bad_col" || entry.loans.contains "bad_col")=false := by
    simp only [writableBad,read_loans_free badRead,Bool.or_self]
  have sourceHeader : LoopScope a initialScope start finish :=
    ⟨sourceView,read_bind_scalar (locals "i" (by decide)),(read_bind_other (by decide : "end" ≠ "i")).trans endRead,
      writable_bind_mutable (locals "i" (by decide)),writable_bind_other sourceState (by decide),writable_bind_other sourceColumn (by decide),locals⟩
  have endInput : Inputs p [("end@1289",u64 finish)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [frameP]
    exact (show c.frame.read p.state "end@1289" = c.frame.read c.state "end@1289" from
      effectP.2.2.2.2.2 "end@1289" (by simp [scanLineFn,LaserFragment.fn_934,paramNames])).trans
      (inputs ("end@1289",u64 finish) (by simp))
  have scanCopy := scan
  obtain ⟨src,toks,pool,bounded,nref,baseBound,nonempty,bound,depthBound,_⟩ := scanCopy
  have header : LoopHeader a initial start finish available headIR initialScope initial start 1 :=
    ⟨Split.live_todo liveP _,invP,scan_flags_initial scan,⟨depthBound,baseBound⟩,endInput,sourceHeader,fields,sourceBad,
      (localEffect.machineRead (by simp : "toks" ∉ ["i"])).trans tokensRead,free,shared⟩
  have sourceInv := outer_invariants sourceHeader (Nat.le_of_lt nonempty) bound
  cases outer_loop_joint callees a initial initial start finish start available 1 headIR initialScope none restIR header rfl (Or.inl rfl) with
  | normal t final loop frame callers pending source shared =>
    have path := prefixPath.trans loop
    have fullCallers : t.callers=c.callers := callers.trans callersP
    have fullFrame : t.frame=c.frame := frame.trans frameP
    have checked : Checked lexerS3 a scanLineFn.body c .returned [u32 0] t :=
      SafePath.returned path pending rfl fullCallers
    have sourceBody : BodyPath fullLayouts fullProgram scanLine.body entry (.returned (Val.nat .u32 0)) final := by
      rw [scan_line_shape]
      apply BodyPath.letMut (ExprPath.var startRead)
      apply BodyPath.annotatedLoop sourceInv
      exact source [.result (.num .u32 0)] (.returned (Val.nat .u32 0)) final (BodyPath.result (ExprPath.num (by decide)))
    exact ⟨[u32 0],t,Val.nat .u32 0,final,checked,fullFrame,fullCallers,sourceBody,
      (by intro impossible; cases impossible),rfl,(by simpa only [headIR,frameP,initBase] using shared)⟩
  | returned t final code loop frame callers pending source shared =>
    have path := prefixPath.trans loop
    have fullCallers : t.callers=c.callers := callers.trans callersP
    have fullFrame : t.frame=c.frame := frame.trans frameP
    obtain ⟨es,rest,pendingIR,values⟩ := pending
    have checked : Checked lexerS3 a scanLineFn.body c .returned [u32 code] t :=
      SafePath.returned path pendingIR values fullCallers
    have sourceBody : BodyPath fullLayouts fullProgram scanLine.body entry (.returned (Val.nat .u32 code)) final := by
      rw [scan_line_shape]
      apply BodyPath.letMut (ExprPath.var startRead)
      apply BodyPath.annotatedLoop sourceInv
      exact source [.result (.num .u32 0)] (.returned (Val.nat .u32 code)) final ⟨rfl,rfl⟩
    exact ⟨[u32 code],t,Val.nat .u32 code,final,checked,fullFrame,fullCallers,sourceBody,
      (by intro impossible; cases impossible),rfl,(by simpa only [headIR,frameP,initBase] using shared)⟩

#print axioms scan_line_normal
#print axioms scan_line_trap
end S6.ScanLine
