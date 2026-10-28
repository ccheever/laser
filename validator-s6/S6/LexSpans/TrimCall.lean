import S6.LexSpans.TrimCallee
import S6.ScanLine.EndpointCall

/-!
[inferred] Compose trimmed_end at its real root IR frame and actual source
argument Scope, restoring the source caller heap and all permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete root helper call/copy-out boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem trim_call_joint (helpers : Joint.HelpersReady) (a : EntryInput) (c : Config) (s : Scope)
    (begin finish : Nat) (src : Source a c) (live : LiveFrame lexSpansFn c)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [("$callArgument67",u64 begin),("$callArgument68",u64 finish)])
    (view : SourceView a s)
    (firstValue : ExprPath fullLayouts fullProgram firstExpr (readBorrow s "b") (Val.nat .size begin) (readBorrow s "b"))
    (lastValue : ExprPath fullLayouts fullProgram lastExpr (readBorrow s "b") (Val.nat .size finish) (readBorrow s "b"))
    (shared : Joint.Entry.heap c s) :
    ∃ (value : Nat) (t : Config), Checked lexerS3 a RootPhysical.trimCall c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect RootPhysical.keep c.frame c.state t.state ∧
      t.frame.read t.state "$callResult69" = .ok (u64 value) ∧
      ExprPath fullLayouts fullProgram (.call trimmedEnd.name [.var "b",firstExpr,lastExpr]) s (Val.nat .size value) s ∧
      Joint.Entry.heap t s ∧ LiveFrame lexSpansFn t ∧ Source a t ∧ RootPhysical.TrimGuarantee .trim a c.state.mem begin finish value ∧
      (∀ name, name ≠ "$callResult69" → t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : lexSpansFn.locals.find? (·.name == "$callResult69") =
      some ⟨"$callResult69",.int .w64 .unsigned .size,"$callResult69"⟩ := by rfl
  obtain ⟨target,binding,type⟩ := CoreRules.binding_of_decl live.shape declared
  have currentRank : callRank LaserFragment.fn_950.name < callRank c.frame.function := by
    rw [live.function]
    decide
  have ranks : ∀ caller ∈ c.callers, callRank LaserFragment.fn_950.name < callRank caller.frame.function := by
    intro caller member
    have bound := live.callers caller member
    change 4 < callRank caller.frame.function at bound
    have localRank : callRank LaserFragment.fn_950.name < 4 := by decide
    omega
  let callee := {RootPhysical.trimmedCallee .trim a c "$callResult69" begin finish with todo := []}
  let entry := sliceEntry trimmedEnd s a "begin" "finish" begin finish
  have ready : FrameReady LaserFragment.fn_950 callee :=
    RootPhysical.trimmed_ready .trim a c "$callResult69" begin finish live.fresh currentRank ranks
  have readable := buffer_readable (context_read_of_machine_read view.read)
  have entrySource : Joint.Entry.source a entry := by
    simp [Joint.Entry.source,entry,sliceEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      List.find?,readable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have calleeSource : Source a callee := RootPhysical.trimmed_source (dst := "$callResult69") .trim src
  have calleeInputs : Inputs callee [("begin@4967",u64 begin),("finish@4980",u64 finish)] :=
    RootPhysical.trimmed_inputs .trim a c "$callResult69" begin finish
  have contract : Joint.Entry.trimmed_end a {callee with callers := stoppedCallers callee.callers} entry :=
    ⟨begin,finish,calleeSource,ordered,bound,calleeInputs,entrySource,rfl,rfl,
      (by intro name member; rfl),shared.1,shared.2⟩
  let Q : Nat → Prop := fun value => RootPhysical.TrimGuarantee .trim a c.state.mem begin finish value ∧ ∃ final,
    BodyPath fullLayouts fullProgram trimmedEnd.body entry (.returned (Val.nat .size value)) final ∧
      final.context.heap = s.context.heap
  have summary : Triple lexerS3 a (fun d => d = callee) LaserFragment.fn_950.body
      (returns fun values t => ∃ value, values = [u64 value] ∧ Q value ∧
        Effect LaserFragment.fn_950 callee t (fun _ => False)) := by
    intro d same
    subst d
    obtain ⟨value,last,final,checked,frame,guarantee,effect,body,heap⟩ :=
      trim_callee_spec helpers a callee entry begin finish ready calleeSource ordered bound calleeInputs contract trim_slice_plain
    obtain ⟨count,segment,safe,immutable⟩ := checked
    exact ⟨.returned,[u64 value],{last with callers := callee.callers},count,segment,⟨value,rfl,⟨guarantee,final,body,heap⟩,effect⟩,safe,immutable⟩
  have prepared : prepareCall lexerS3 c ["$callResult69"] LaserFragment.fn_950.name
      [.buffer "b",.value (.local "$callArgument67"),.value (.local "$callArgument68")] =
      .ok {callee with todo := [.stmt LaserFragment.fn_950.body]} :=
    RootPhysical.trimmed_call_prepared .trim a c "$callResult69" "$callArgument67" "$callArgument68"
      begin finish binding (by rw [type])
      (inputs ("$callArgument67",u64 begin) (by simp))
      (inputs ("$callArgument68",u64 finish) (by simp)) src (fun b hb => (live.bounds b hb).1) currentRank ranks
  have oldCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell := by
    intro cell old
    change (if cell = c.state.nextCell+1 then some (u64 finish) else
      if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = c.state.cells cell
    rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]
  have calleeBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell := by
    intro b member
    exact (CoreRules.shifted_bounds LaserFragment.fn_950.locals c.state.nextCell b member).2.2
  obtain ⟨value,t,checked,q,frame,effect,result,other⟩ :=
    Scanners.read_call (readonly := RootPhysical.keep) c callee LaserFragment.fn_950 "$callResult69" LaserFragment.fn_950.name
      [.buffer "b",.value (.local "$callArgument67"),.value (.local "$callArgument68")]
      (⟨"lexer.lsr",215,15,[]⟩ : Site) u64 Q (.int .w64 .unsigned .size) (fun d => d = callee) prepared rfl rfl summary
      rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+_; omega) oldCells calleeBounds rfl
      rfl (by intro value; rfl) live.distinct (fun b hb => (live.bounds b hb).1)
      target binding (by rw [type]) (by simp [RootPhysical.keep,LexState.names])
  obtain ⟨guarantee,final,body,heap⟩ := q
  have arguments : ArgumentsPath fullLayouts fullProgram trimmedEnd trimmedEnd.params
      [.var "b",firstExpr,lastExpr] [] [] s.context.reservations s.loans s entry s.context [] :=
    slice_arguments rfl view.read firstValue lastValue
  have copy : copyOut s.context final.context [] = .ok s.context := by
    simp only [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  have sourceCall : ExprPath fullLayouts fullProgram
      (.call trimmedEnd.name [.var "b",firstExpr,lastExpr]) s (Val.nat .size value) s :=
    ExprPath.call (fn := trimmedEnd) (by rfl) arguments body copy
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  refine ⟨value,t,checked,frame,callers,effect,by simpa only [frame] using result,sourceCall,
    ⟨effect.memory.trans shared.1,effect.initialized.trans shared.2⟩,?_,?_,?_,?_⟩
  · exact live.after frame callers effect.grows (effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh)
  · exact source_of_same_bytes src frame effect.memory effect.initialized
  · exact guarantee
  · intro name different
    rw [frame]
    exact other name different

#print axioms trim_call_joint
end S6.LexSpans
