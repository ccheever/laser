import S6.ScanLine.EndpointCallee

/-!
[inferred] The two real endpoint calls compose the assumed joint through actual
argument scopes and S3's generic read-call rule. The source caller is restored
exactly, and every scan inout is retained through the captured caller frame.
-- @ref LLP 0002.003.001#8-the-s6-pilot — endpoint call composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem endpoint_call_joint_view (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (which : EndpointHelper)
    (begin finish : Nat) (src : Source a c) (live : LiveFrame scanLineFn c)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [((Scan.endpointSite which).firstArgument,u64 begin),((Scan.endpointSite which).lastArgument,u64 finish)])
    (view : SourceView a s)
    (cursorRead : machineRead s.context s.loans "i" = .ok (Val.nat .size begin))
    (limitRead : machineRead s.context s.loans "end" = .ok (Val.nat .size finish))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ (value : Nat) (t : Config), Checked lexerS3 a (Scan.endpointStatement which) c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
      t.frame.read t.state (Scan.endpointSite which).destination = .ok (u64 value) ∧
      ExprPath fullLayouts fullProgram (.call (endpointSurface which).name [.var "b",.var "i",.var "end"]) s (Val.nat .size value) s ∧
      SharedStateAgree scanLineFn c.frame t.state s.context ∧ LiveFrame scanLineFn t ∧ Source a t ∧ EndpointGuarantee which a c.state.mem begin finish value ∧
      (∀ name, name ≠ (Scan.endpointSite which).destination → t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : scanLineFn.locals.find? (·.name == (Scan.endpointSite which).destination) =
      some ⟨(Scan.endpointSite which).destination,.int .w64 .unsigned .size,(Scan.endpointSite which).destination⟩ := by cases which <;> rfl
  obtain ⟨target,binding,type⟩ := CoreRules.binding_of_decl live.shape declared
  have currentRank : callRank which.fn.name < callRank c.frame.function := by
    rw [live.function]
    cases which <;> decide
  have ranks : ∀ caller ∈ c.callers, callRank which.fn.name < callRank caller.frame.function := by
    intro caller member
    have bound := live.callers caller member
    change 3 < callRank caller.frame.function at bound
    have localRank : callRank which.fn.name < 3 := by cases which <;> decide
    omega
  let callee := {endpointCallee which a c (Scan.endpointSite which).destination begin finish with todo := []}
  let entry := sliceEntry (endpointSurface which) s a "start" "limit" begin finish
  have ready : FrameReady which.fn callee :=
    endpoint_ready which a c (Scan.endpointSite which).destination begin finish live.fresh currentRank ranks
  have readable := buffer_readable (context_read_of_machine_read view.read)
  have entrySource : Joint.Entry.source a entry := by
    simp [Joint.Entry.source,entry,sliceEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      List.find?,readable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have calleeSource : Source a callee := endpoint_source (dst := (Scan.endpointSite which).destination) which src
  have calleeInputs : Inputs callee [(which.first,u64 begin),(which.last,u64 finish)] :=
    endpoint_inputs which a c (Scan.endpointSite which).destination begin finish
  have contract : endpointContract which a {callee with callers := stoppedCallers callee.callers} entry :=
    ⟨begin,finish,calleeSource,ordered,bound,calleeInputs,entrySource,rfl,rfl,
      (by intro name member; rfl),shared.1,shared.2.1⟩
  let Q : Nat → Prop := fun value => EndpointGuarantee which a c.state.mem begin finish value ∧ ∃ final,
    BodyPath fullLayouts fullProgram (endpointSurface which).body entry (.returned (Val.nat .size value)) final ∧
      final.context.heap = s.context.heap
  have summary : Triple lexerS3 a (fun d => d = callee) which.fn.body
      (returns fun values t => ∃ value, values = [u64 value] ∧ Q value ∧
        Effect which.fn callee t (fun _ => False)) := by
    intro d same
    subst d
    obtain ⟨value,last,final,checked,frame,guarantee,effect,body,heap⟩ :=
      endpoint_callee_spec callees which a callee entry begin finish ready calleeSource ordered bound calleeInputs contract slice_plain
    obtain ⟨count,segment,safe,immutable⟩ := checked
    exact ⟨.returned,[u64 value],{last with callers := callee.callers},count,segment,⟨value,rfl,⟨guarantee,final,body,heap⟩,effect⟩,safe,immutable⟩
  have prepared : prepareCall lexerS3 c [(Scan.endpointSite which).destination] which.fn.name
      [.buffer "b",.value (.local (Scan.endpointSite which).firstArgument),.value (.local (Scan.endpointSite which).lastArgument)] =
      .ok {callee with todo := [.stmt which.fn.body]} :=
    endpoint_call_prepared which a c (Scan.endpointSite which).destination (Scan.endpointSite which).firstArgument (Scan.endpointSite which).lastArgument
      begin finish binding (by rw [type])
      (inputs ((Scan.endpointSite which).firstArgument,u64 begin) (by simp))
      (inputs ((Scan.endpointSite which).lastArgument,u64 finish) (by simp)) src (fun b hb => (live.bounds b hb).1) currentRank ranks
  have oldCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell := by
    intro cell old
    change (if cell = c.state.nextCell+1 then some (u64 finish) else
      if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = c.state.cells cell
    rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]
  have calleeBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell := by
    intro b member
    exact (CoreRules.shifted_bounds which.fn.locals c.state.nextCell b member).2.2
  obtain ⟨value,t,checked,q,frame,effect,result,other⟩ :=
    Scanners.read_call (readonly := Scan.scanReadonly) c callee which.fn (Scan.endpointSite which).destination which.fn.name
      [.buffer "b",.value (.local (Scan.endpointSite which).firstArgument),.value (.local (Scan.endpointSite which).lastArgument)]
      (Scan.endpointSite which).site u64 Q (.int .w64 .unsigned .size) (fun d => d = callee) prepared rfl rfl summary
      rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+_; omega) oldCells calleeBounds rfl
      (by change which.fn.results = _; rw [endpoint_results]) (by intro value; rfl) live.distinct (fun b hb => (live.bounds b hb).1)
      target binding (by rw [type]) (by cases which <;> simp [Scan.scanReadonly,Scan.endpointSite])
  obtain ⟨guarantee,final,body,heap⟩ := q
  have arguments : ArgumentsPath fullLayouts fullProgram (endpointSurface which) (endpointSurface which).params
      [.var "b",.var "i",.var "end"] [] [] s.context.reservations s.loans s entry s.context [] :=
    slice_arguments (by cases which <;> rfl) view.read (ExprPath.var (read_borrow_scalar cursorRead))
      (ExprPath.var (read_borrow_scalar limitRead))
  have copy : copyOut s.context final.context [] = .ok s.context := by
    simp only [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  have sourceCall : ExprPath fullLayouts fullProgram
      (.call (endpointSurface which).name [.var "b",.var "i",.var "end"]) s (Val.nat .size value) s :=
    ExprPath.call (fn := endpointSurface which) (by cases which <;> rfl) arguments body copy
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  refine ⟨value,t,checked,frame,callers,effect,by simpa only [frame] using result,sourceCall,
    shared_alloc_read_effect shared effect,?_,?_,?_,?_⟩
  · exact live.after frame callers effect.grows (effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh)
  · exact source_of_same_bytes src frame effect.memory effect.initialized
  · exact guarantee
  · intro name different
    rw [frame]
    exact other name different

theorem endpoint_call_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (which : EndpointHelper)
    (begin finish : Nat) (src : Source a c) (live : LiveFrame scanLineFn c)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [((Scan.endpointSite which).firstArgument,u64 begin),((Scan.endpointSite which).lastArgument,u64 finish)])
    (header : CursorScope a s begin finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ (value : Nat) (t : Config), Checked lexerS3 a (Scan.endpointStatement which) c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
      t.frame.read t.state (Scan.endpointSite which).destination = .ok (u64 value) ∧
      ExprPath fullLayouts fullProgram (.call (endpointSurface which).name [.var "b",.var "i",.var "end"]) s (Val.nat .size value) s ∧
      SharedStateAgree scanLineFn c.frame t.state s.context ∧ LiveFrame scanLineFn t ∧ Source a t ∧ EndpointGuarantee which a c.state.mem begin finish value ∧
      (∀ name, name ≠ (Scan.endpointSite which).destination → t.frame.read t.state name = c.frame.read c.state name) :=
  endpoint_call_joint_view callees a c s which begin finish src live ordered bound inputs
    header.view header.cursor header.limit shared

#print axioms endpoint_call_joint
end S6.ScanLine
