import S6.ScanLine.NumberCallee
import Validator.Showcase.LexerCore.ScanNumberSite

/-!
[inferred] The real overflow call composes the assumed joint through actual
argument scopes and S3's generic read-call rule. The source caller is restored
exactly, and every scan inout is retained through the captured caller frame.
-- @ref LLP 0002.003.001#8-the-s6-pilot — numeric overflow call composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem number_call_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (begin cursor finish : Nat) (src : Source a c) (pool : Pool a c) (live : LiveFrame scanLineFn c)
    (number : NumberSlice a c.state.mem begin cursor)
    (inputs : Inputs c [(Scan.numberSite.firstArgument,u64 begin),(Scan.numberSite.lastArgument,u64 cursor)])
    (header : CursorScope a s cursor finish)
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size begin))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ (flag : Bool) (t : Config), Checked lexerS3 a Scan.numberStatement c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
      t.frame.read t.state Scan.numberSite.destination = .ok (.bool flag) ∧
      ExprPath fullLayouts fullProgram (.call "number_overflows" [.var "b",.var "begin",.var "i"]) s (.bool flag) s ∧
      SharedStateAgree scanLineFn c.frame t.state s.context ∧ LiveFrame scanLineFn t ∧ Source a t ∧ Pool a t ∧
      (∀ name, name ≠ Scan.numberSite.destination → t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : scanLineFn.locals.find? (·.name == Scan.numberSite.destination) =
      some ⟨Scan.numberSite.destination,.bool,Scan.numberSite.destination⟩ := rfl
  obtain ⟨target,binding,type⟩ := CoreRules.binding_of_decl live.shape declared
  have currentRank : callRank LaserFragment.fn_938.name < callRank c.frame.function := by
    rw [live.function]
    decide
  have ranks : ∀ caller ∈ c.callers, callRank LaserFragment.fn_938.name < callRank caller.frame.function := by
    intro caller member
    have bound := live.callers caller member
    change 3 < callRank caller.frame.function at bound
    change 1 < callRank caller.frame.function
    omega
  let callee := {numberCallee a c Scan.numberSite.destination begin cursor with todo := []}
  let entry := sliceEntry numberOverflows s a "begin" "end" begin cursor
  have ready : FrameReady LaserFragment.fn_938 callee :=
    number_ready a c Scan.numberSite.destination begin cursor live.fresh currentRank ranks
  have readable := buffer_readable (context_read_of_machine_read header.view.read)
  have entrySource : Joint.Entry.source a entry := by
    simp [Joint.Entry.source,entry,sliceEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      List.find?,readable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have contract : Joint.Entry.number_overflows a callee entry :=
    ⟨begin,cursor,number_source (dst := Scan.numberSite.destination) src,
      number_pool (dst := Scan.numberSite.destination) src pool,number,
      number_inputs a c Scan.numberSite.destination begin cursor,entrySource,rfl,rfl,
      (by intro name member; rfl),shared.1,shared.2.1⟩
  let Q : Bool → Prop := fun flag => ∃ final,
    BodyPath fullLayouts fullProgram numberOverflows.body entry (.returned (.bool flag)) final ∧
      final.context.heap = s.context.heap
  have summary : Triple lexerS3 a (fun d => d = callee) LaserFragment.fn_938.body
      (returns fun values t => ∃ flag, values = [.bool flag] ∧ Q flag ∧
        Effect LaserFragment.fn_938 callee t (fun _ => False)) := by
    intro d same
    subst d
    obtain ⟨flag,last,final,checked,effect,body,heap⟩ := number_callee_spec callees callee entry ready contract
    obtain ⟨count,segment,safe,immutable⟩ := checked
    exact ⟨.returned,[.bool flag],last,count,segment,⟨flag,rfl,⟨final,body,heap⟩,effect⟩,safe,immutable⟩
  have prepared : prepareCall lexerS3 c [Scan.numberSite.destination] LaserFragment.fn_938.name
      [.buffer "b",.value (.local Scan.numberSite.firstArgument),.value (.local Scan.numberSite.lastArgument)] =
      .ok {callee with todo := [.stmt LaserFragment.fn_938.body]} :=
    number_call_prepared a c Scan.numberSite.destination Scan.numberSite.firstArgument Scan.numberSite.lastArgument
      begin cursor binding (by rw [type])
      (inputs (Scan.numberSite.firstArgument,u64 begin) (by simp))
      (inputs (Scan.numberSite.lastArgument,u64 cursor) (by simp)) src (fun b hb => (live.bounds b hb).1) currentRank ranks
  have oldCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell := by
    intro cell old
    change (if cell = c.state.nextCell+1 then some (u64 cursor) else
      if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = c.state.cells cell
    rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]
  have calleeBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell := by
    intro b member
    exact (CoreRules.shifted_bounds LaserFragment.fn_938.locals c.state.nextCell b member).2.2
  obtain ⟨flag,t,checked,q,frame,effect,result,other⟩ :=
    Scanners.read_call (readonly := Scan.scanReadonly) c callee LaserFragment.fn_938 Scan.numberSite.destination LaserFragment.fn_938.name
      [.buffer "b",.value (.local Scan.numberSite.firstArgument),.value (.local Scan.numberSite.lastArgument)]
      Scan.numberSite.site Value.bool Q .bool (fun d => d = callee) prepared rfl rfl summary
      rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+_; omega) oldCells calleeBounds rfl
      rfl (by intro flag; rfl) live.distinct (fun b hb => (live.bounds b hb).1)
      target binding (by rw [type]) (by simp [Scan.scanReadonly,Scan.numberSite])
  obtain ⟨final,body,heap⟩ := q
  have arguments : ArgumentsPath fullLayouts fullProgram numberOverflows numberOverflows.params
      [.var "b",.var "begin",.var "i"] [] [] s.context.reservations s.loans s entry s.context [] :=
    slice_arguments rfl header.view.read (ExprPath.var (read_borrow_scalar beginRead))
      (ExprPath.var (read_borrow_scalar header.cursor))
  have copy : copyOut s.context final.context [] = .ok s.context := by
    simp only [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  have sourceCall : ExprPath fullLayouts fullProgram
      (.call "number_overflows" [.var "b",.var "begin",.var "i"]) s (.bool flag) s :=
    ExprPath.call (fn := numberOverflows) rfl arguments body copy
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  refine ⟨flag,t,checked,frame,callers,effect,by simpa only [frame] using result,sourceCall,
    shared_alloc_read_effect shared effect,?_,?_,?_,?_⟩
  · exact live.after frame callers effect.grows (effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh)
  · exact source_of_same_bytes src frame effect.memory effect.initialized
  · exact pool_of_same_bytes pool frame effect.memory effect.initialized
  · intro name different
    rw [frame]
    exact other name different

#print axioms number_call_joint
end S6.ScanLine
