import S6.LexSpans.EmitArguments
import S6.LexSpans.Schema.State
import S6.ScanLine.EmitCallee
import S6.ScanLine.Closed
import Validator.Showcase.LexerCore.RootIndentScan.EmitEffect
import Validator.Showcase.LexerCore.RootIndentScan.EmitReady
import Validator.Showcase.LexerCore.RootIndentScan.EmitPrepare
import S6.ScanLine.CallReturn
import Validator.Showcase.LexerCore.ScanCommit.Cursor

/-!
[inferred] Both machines perform the real emit call. The IR aliases eight State
cells; the source copies its actual record back, retaining every named field.
-- @ref LLP 0002.003.001#8-the-s6-pilot — real emit_fields call, return and copy-out.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def emitReturned (s : Scope) (heap : State) (actual : List (String × Val)) : Scope :=
  {s with context := ({s.context with heap}).set "s" (.record actual)}

theorem emit_call_joint (helpers : Joint.HelpersReady) (a : EntryInput) (c : Config) (s : Scope)
    (state : LexState) (kind first last col available : Nat)
    (arg0 arg1 arg2 arg3 : Name) (site : Site)
    (live : LiveFrame lexSpansFn c) (src : Source a c) (tokens : Tokens a c)
    (bounded : state.Bounded a) (prefix_ : TokenPrefix a c state.ntok) (credit : Credit a state.ntok available)
    (kindBound : kind ≤ 41) (ordered : first ≤ last) (bound : last ≤ a.n)
    (lower : 1 ≤ col) (upper : col+(last-first) ≤ a.n+1) (space : state.nref=0 → 1 ≤ available)
    (inputs : Inputs c (state.values "s@5117"))
    (read0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (read1 : c.frame.read c.state arg1 = .ok (u64 first))
    (read2 : c.frame.read c.state arg2 = .ok (u64 last))
    (read3 : c.frame.read c.state arg3 = .ok (u64 col))
    (params : Parameters a s) (fields : Joint.FieldEntry.state s state) (schema : Schema.StateOK s)
    (writable : (s.readonly.contains "s" || s.loans.contains "s") = false)
    (kindPath : ExprPath fullLayouts fullProgram kindExpr (emitBorrow s) (Val.nat .u32 kind) (emitBorrow s))
    (firstPath : ExprPath fullLayouts fullProgram firstExpr (emitBorrow s) (Val.nat .size first) (emitBorrow s))
    (lastPath : ExprPath fullLayouts fullProgram lastExpr (emitBorrow s) (Val.nat .size last) (emitBorrow s))
    (colPath : ExprPath fullLayouts fullProgram colExpr (emitBorrow s) (Val.nat .size col) (emitBorrow s))
    (heap : Joint.Entry.heap c s) :
    ∃ t final,
      Checked lexerS3 a (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
        .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Effect lexSpansFn c t (TokenRange a state.ntok (if state.nref=0 then 1 else 0)) ∧
      ExprPath fullLayouts fullProgram (.call "emit" (emitArgs kindExpr firstExpr lastExpr colExpr)) s .unit final ∧
      Joint.FieldEntry.state final {state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} ∧
      Schema.StateOK final ∧ Parameters a final ∧ SharedStateAgree lexSpansFn c.frame t.state final.context ∧
      Inputs t (({state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} : LexState).values "s@5117") ∧
      TokenPrefix a t (state.ntok+(if state.nref=0 then 1 else 0)) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ "s" → machineRead final.context final.loans name = machineRead s.context s.loans name) ∧
      final.loans = s.loans ∧ final.readonly = s.readonly ∧
      LiveFrame lexSpansFn t ∧ Source a t ∧ Tokens a t := by
  obtain ⟨slots,bundle⟩ := RootSplit.IndentScan.root_state_bundle live
  have holds := bundle.holds inputs
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have rank := live.callers caller member
    change 4 < callRank caller.frame.function at rank
    omega
  let callee := Lexer.emitEntry a c slots kind first last col
  have ready : FrameReady LaserFragment.fn_933 callee := RootSplit.IndentScan.root_emit_ready a c slots state kind first last col bundle holds live.fresh currentRank ranks
  obtain ⟨actual,actualMachine,agree⟩ := fields
  have actualRead := context_read_of_machine_read actualMachine
  obtain ⟨typedFields,typedRead,typedOK⟩ := schema
  have fieldsEq : typedFields = actual := Val.record.inj (Except.ok.inj (typedRead.symm.trans actualMachine))
  subst typedFields
  let entry := emitScope s a actual kind first last col
  have readable := buffer_readable (context_read_of_machine_read params.tokens)
  have data : EmitFieldsData a entry state actual kind first last col := by
    refine ⟨?_,by rfl,agree,by rfl,by rfl,by rfl,by rfl,by rfl⟩
    simp [entry,S6.ScanLine.emitScope,S6.Surface.calleeScope,callEntry,machineRead,Surface.Context.read,List.find?,readable,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨stopped,middle,body,calleeFrame,calleeCallers,calleeEffect,afterInputs,afterPrefix,sourceBody,calleeShared,recordRead,recordAgree⟩ :=
    emit_callee_joint (callees_of_helpers helpers) a callee entry state actual kind first last col available ready (emit_tokens tokens)
      bounded prefix_ credit kindBound ordered bound lower upper space (RootSplit.IndentScan.root_emit_inputs bundle holds) data heap
  let lastIR := {stopped with callers := callee.callers}
  let resumed : Config := ⟨lastIR.state,c.frame,c.todo,c.callers⟩
  have prepared : prepareCall lexerS3 c [] "emit"
      [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),
       .value (.local arg3),.inout (LexState.names "s@5117")] =
      .ok {callee with todo := [.stmt LaserFragment.fn_933.body]} :=
    RootSplit.IndentScan.root_emit_prepared a c slots arg0 arg1 arg2 arg3 kind first last col
      read0 read1 read2 read3 tokens bundle (fun b hb => (live.bounds b hb).1) currentRank ranks
  have returnStep : step lexerS3 lastIR = .next resumed := by
    cases body.segment with
    | returned path pending scope values =>
      rename_i rest exprs
      have returnOk : returnValues {lastIR with todo := rest} [] = .ok (.next resumed) := by
        have arity : ([] : List Value).length = lastIR.frame.results.length := by rw [calleeFrame]; rfl
        have typed : (lastIR.frame.results.zip []).all (fun (ty,v) => ty.accepts v) = true := by rw [calleeFrame]; rfl
        have result := return_frame lastIR.frame (⟨c.frame,c.todo,[]⟩ : Caller) c.callers lastIR.state lastIR.state rest [] arity typed rfl
        exact result
      have result := step_return lexerS3 {lastIR with todo := rest} exprs [] (.next resumed) values returnOk
      simpa only [←pending] using result
  have checked : Checked lexerS3 a (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
    .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] resumed :=
    call_body_checked prepared rfl rfl body returnStep rfl rfl rfl rfl
  have effect : Effect LaserFragment.fn_933 callee lastIR
      (TokenRange a state.ntok (if state.nref=0 then 1 else 0)) ["s@989.ntok"] :=
    ⟨calleeEffect.1,rfl,calleeEffect.2.2⟩
  have afterBundle := (RootSplit.IndentScan.root_emit_bundle (a := a) (kind := kind) (begin := first) (finish := last) (col := col) bundle).after calleeFrame effect.2.2.1
  have grows : c.state.nextCell ≤ resumed.state.nextCell := by
    have grow := effect.2.2.1
    change c.state.nextCell+40 ≤ stopped.state.nextCell at grow
    change c.state.nextCell ≤ stopped.state.nextCell
    omega
  have callerBundle : StateBundle resumed "s@5117" slots := bundle.after rfl grows
  have callerInputs := callerBundle.inputs (afterBundle.holds afterInputs)
  have callerEffect := RootSplit.IndentScan.root_emit_effect_restored a c resumed lastIR slots state kind first last col
    (if state.nref=0 then 1 else 0) live bundle inputs callerInputs rfl rfl rfl effect
  have reads := RootSplit.IndentScan.root_emit_read_preserved a c resumed lastIR slots state kind first last col
    (if state.nref=0 then 1 else 0) live bundle inputs callerInputs rfl rfl effect
  let returnedRecord := if state.nref=0 then updatedFields actual "ntok" (Val.nat .size (state.ntok+1)) else actual
  let final := emitReturned s middle.context.heap returnedRecord
  have copy : copyOut s.context middle.context [("s","s")] = .ok final.context := by
    simp [copyOut,callExit,recordRead,returnedRecord,final,emitReturned,List.foldlM,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have sourceCall : ExprPath fullLayouts fullProgram (.call "emit" (emitArgs kindExpr firstExpr lastExpr colExpr)) s .unit final :=
    ExprPath.callNormal (fn := emit) rfl
      (emit_arguments params kindPath firstPath lastPath colPath actualMachine
        (Bool.or_eq_false_iff.mp writable).1) sourceBody copy
  have finalFields : Joint.FieldEntry.state final {state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} := by
    refine ⟨returnedRecord,?_,recordAgree⟩
    simp only [final,emitReturned,machineRead,(Bool.or_eq_false_iff.mp writable).2,
      Bool.false_eq_true,↓reduceIte,read_set_record]
  have finalSchema : Schema.StateOK final := by
    refine ⟨returnedRecord,?_,?_⟩
    · simp only [final,emitReturned,machineRead,(Bool.or_eq_false_iff.mp writable).2,
        Bool.false_eq_true,↓reduceIte,read_set_record]
    · by_cases zero : state.nref = 0
      · simp only [returnedRecord,zero,ite_true]
        intro pair member
        rcases List.mem_cons.mp member with rfl | old
        · exact ⟨by change "ntok" ∈ stateNames; decide,Schema.field_write_type (by decide : "ntok" ∈ stateNames),by simp [Schema.DeepOK,Val.nat]⟩
        · exact typedOK pair (List.mem_filter.mp old).1
      · simpa only [returnedRecord,zero,ite_false] using typedOK
  have other : ∀ name, name ≠ "s" → machineRead final.context final.loans name = machineRead s.context s.loans name := by
    intro name different
    simp only [final,emitReturned,machineRead,read_set_other _ _ _ _ different,read_heap]
  have memory : resumed.state.mem = final.context.heap.mem := calleeShared.1
  have init : resumed.state.initialized = final.context.heap.initialized := calleeShared.2.1
  have srcFinal : Source a resumed := source_of_immutable src rfl callerEffect.2.2.2.2.2.1 checked.immutable
  have finalParams : Parameters a final :=
    ⟨(other "b" (by decide)).trans params.source,(other "toks" (by decide)).trans params.tokens,
      (other "refs" (by decide)).trans params.refs,(other "levels" (by decide)).trans params.levels,
      (other "saved" (by decide)).trans params.saved,(other "n" (by decide)).trans params.n,
      (other "tok_cap" (by decide)).trans params.cap,params.locals,params.free⟩
  have wholeShared : SharedStateAgree lexSpansFn c.frame resumed.state final.context := by
    refine ⟨memory,init,?_⟩
    simp [InoutsAgree,lexSpansFn,LaserFragment.fn_935]
  exact ⟨resumed,final,checked,callerEffect,sourceCall,finalFields,finalSchema,finalParams,wholeShared,callerInputs,
    afterPrefix,reads,other,rfl,rfl,live.after rfl rfl grows effect.2.2.2.1,srcFinal,
    tokens_of_immutable tokens rfl callerEffect.2.2.2.2.2.1 checked.immutable⟩

#print axioms emit_call_joint
end S6.LexSpans
