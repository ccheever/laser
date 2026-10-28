import S6.LexSpans.DeclarationCallee
import S6.ScanLine.EndpointCall
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationPrep

/-!
[inferred] Compose declaration at its real root IR frame and actual source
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

theorem declaration_call_joint (helpers : Joint.HelpersReady) (a : EntryInput) (c : Config) (s : Scope)
    (begin finish : Nat) (src : Source a c) (live : LiveFrame lexSpansFn c)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (view : SourceView a s)
    (firstValue : ExprPath fullLayouts fullProgram firstExpr (readBorrow s "b") (Val.nat .size begin) (readBorrow s "b"))
    (lastValue : ExprPath fullLayouts fullProgram lastExpr (readBorrow s "b") (Val.nat .size finish) (readBorrow s "b"))
    (shared : Joint.Entry.heap c s) :
    ∃ (value : Bool) (t : Config), Checked lexerS3 a RootSplit.Snapshot.declarationCall c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect RootSplit.Structural.keep c.frame c.state t.state ∧
      t.frame.read t.state "$callResult123" = .ok (.bool value) ∧
      ExprPath fullLayouts fullProgram (.call declaration.name [.var "b",firstExpr,lastExpr]) s (.bool value) s ∧
      Joint.Entry.heap t s ∧ LiveFrame lexSpansFn t ∧ Source a t ∧ RootSplit.Snapshot.Declaration.DeclGuarantee a c.state.mem begin finish value ∧
      (∀ name, name ≠ "$callResult123" → t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : lexSpansFn.locals.find? (·.name == "$callResult123") =
      some ⟨"$callResult123",.bool,"$callResult123"⟩ := by rfl
  obtain ⟨target,binding,type⟩ := CoreRules.binding_of_decl live.shape declared
  have currentRank : callRank RootSplit.Snapshot.Declaration.fn.name < callRank c.frame.function := by
    rw [live.function]
    decide
  have ranks : ∀ caller ∈ c.callers, callRank RootSplit.Snapshot.Declaration.fn.name < callRank caller.frame.function := by
    intro caller member
    have bound := live.callers caller member
    change 4 < callRank caller.frame.function at bound
    have localRank : callRank RootSplit.Snapshot.Declaration.fn.name < 4 := by decide
    omega
  let callee := {RootSplit.Snapshot.Declaration.declCallee a c "$callResult123" begin finish with todo := []}
  let entry := sliceEntry declaration s a "start" "limit" begin finish
  have ready : FrameReady RootSplit.Snapshot.Declaration.fn callee :=
    RootSplit.Snapshot.Declaration.decl_ready a c "$callResult123" begin finish live.fresh currentRank ranks
  have readable := buffer_readable (context_read_of_machine_read view.read)
  have entrySource : Joint.Entry.source a entry := by
    simp [Joint.Entry.source,entry,sliceEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      List.find?,readable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have calleeSource : Source a callee := RootSplit.Snapshot.Declaration.decl_source (dst := "$callResult123") src
  have calleeInputs : Inputs callee [(RootSplit.Snapshot.Declaration.first,u64 begin),(RootSplit.Snapshot.Declaration.last,u64 finish)] :=
    RootSplit.Snapshot.Declaration.decl_inputs a c "$callResult123" begin finish
  have contract : Joint.Entry.declaration a {callee with callers := stoppedCallers callee.callers} entry :=
    ⟨begin,finish,calleeSource,ordered,bound,calleeInputs,entrySource,rfl,rfl,
      (by intro name member; rfl),shared.1,shared.2⟩
  let Q : Bool → Prop := fun value => RootSplit.Snapshot.Declaration.DeclGuarantee a c.state.mem begin finish value ∧ ∃ final,
    BodyPath fullLayouts fullProgram declaration.body entry (.returned (.bool value)) final ∧
      final.context.heap = s.context.heap
  have summary : Triple lexerS3 a (fun d => d = callee) RootSplit.Snapshot.Declaration.fn.body
      (returns fun values t => ∃ value, values = [.bool value] ∧ Q value ∧
        Effect RootSplit.Snapshot.Declaration.fn callee t (fun _ => False)) := by
    intro d same
    subst d
    obtain ⟨value,last,final,checked,frame,guarantee,effect,body,heap⟩ :=
      declaration_callee_spec helpers a callee entry begin finish ready calleeSource ordered bound calleeInputs contract shared
    obtain ⟨count,segment,safe,immutable⟩ := checked
    exact ⟨.returned,[.bool value],{last with callers := callee.callers},count,segment,⟨value,rfl,⟨guarantee,final,body,heap⟩,effect⟩,safe,immutable⟩
  have prepared : prepareCall lexerS3 c ["$callResult123"] RootSplit.Snapshot.Declaration.fn.name
      [.buffer "b",.value (.local "$callArgument121"),.value (.local "$callArgument122")] =
      .ok {callee with todo := [.stmt RootSplit.Snapshot.Declaration.fn.body]} :=
    RootSplit.Snapshot.Declaration.decl_call_prepared a c "$callResult123" "$callArgument121" "$callArgument122"
      begin finish binding (by rw [type])
      (inputs ("$callArgument121",u64 begin) (by simp))
      (inputs ("$callArgument122",u64 finish) (by simp)) src (fun b hb => (live.bounds b hb).1) currentRank ranks
  have oldCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell := by
    intro cell old
    change (if cell = c.state.nextCell+1 then some (u64 finish) else
      if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = c.state.cells cell
    rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]
  have calleeBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell := by
    intro b member
    exact (CoreRules.shifted_bounds RootSplit.Snapshot.Declaration.fn.locals c.state.nextCell b member).2.2
  obtain ⟨value,t,checked,q,frame,effect,result,other⟩ :=
    Scanners.read_call (readonly := RootSplit.Structural.keep) c callee RootSplit.Snapshot.Declaration.fn "$callResult123" RootSplit.Snapshot.Declaration.fn.name
      [.buffer "b",.value (.local "$callArgument121"),.value (.local "$callArgument122")]
      (⟨"lexer.lsr",229,38,[]⟩ : Site) Value.bool Q .bool (fun d => d = callee) prepared rfl rfl summary
      rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+_; omega) oldCells calleeBounds rfl
      rfl (by intro value; rfl) live.distinct (fun b hb => (live.bounds b hb).1)
      target binding (by rw [type]) (by simp [RootSplit.Structural.keep,LexState.names])
  obtain ⟨guarantee,final,body,heap⟩ := q
  have arguments : ArgumentsPath fullLayouts fullProgram declaration declaration.params
      [.var "b",firstExpr,lastExpr] [] [] s.context.reservations s.loans s entry s.context [] :=
    slice_arguments rfl view.read firstValue lastValue
  have copy : copyOut s.context final.context [] = .ok s.context := by
    simp only [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  have sourceCall : ExprPath fullLayouts fullProgram
      (.call declaration.name [.var "b",firstExpr,lastExpr]) s (.bool value) s :=
    ExprPath.call (fn := declaration) (by rfl) arguments body copy
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  refine ⟨value,t,checked,frame,callers,effect,by simpa only [frame] using result,sourceCall,
    ⟨effect.memory.trans shared.1,effect.initialized.trans shared.2⟩,?_,?_,?_,?_⟩
  · exact live.after frame callers effect.grows (effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh)
  · exact source_of_same_bytes src frame effect.memory effect.initialized
  · exact guarantee
  · intro name different
    rw [frame]
    exact other name different

#print axioms declaration_call_joint
end S6.LexSpans
