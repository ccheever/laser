import S6.ScanLine.EmitCallee
import S6.ScanLine.CallReturn
import Validator.Showcase.LexerCore.ScanCommit.Cursor

/-!
[inferred] Both machines perform the real emit call. The IR aliases eight State
cells; the source copies its actual record back, retaining every named field.
-- @ref LLP 0002.003.001#8-the-s6-pilot — real emit_fields call, return and copy-out.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def emitReturned (s : Scope) (heap : State) (actual : List (String × Val)) : Scope :=
  {s with context := ({s.context with heap}).set "s" (.record actual)}

theorem emit_call_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (state : LexState) (kind first last col available bad : Nat)
    (live : LiveFrame scanLineFn c) (src : Source a c) (tokens : Tokens a c)
    (bounded : state.Bounded a) (prefix_ : TokenPrefix a c state.ntok) (credit : Credit a state.ntok available)
    (kindBound : kind ≤ 41) (ordered : first ≤ last) (bound : last ≤ a.n)
    (lower : 1 ≤ col) (upper : col+(last-first) ≤ a.n+1) (space : state.nref=0 → 1 ≤ available)
    (inputs : Inputs c (state.values "s@1319"))
    (arguments : Inputs c (ScanSplit.Commit.args kind first last state.base))
    (header : CursorScope a s last finish) (fields : FieldsAgree s.context state)
    (kindRead : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 kind))
    (firstRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size first))
    (column : ExprPath fullLayouts fullProgram emitColumnExpr (emitBorrow s) (Val.nat .size col) (emitBorrow s))
    (tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 bad))
    (badInput : Inputs c [("bad_col@1360",u32 bad)])
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (colEq : col = first-state.base+1) :
    ∃ t final,
      Checked lexerS3 a Scan.emissionStatement c .normal [] t ∧
      Effect scanLineFn c t (TokenRange a state.ntok (if state.nref=0 then 1 else 0)) ["s@1319.ntok"] ∧
      ExprPath fullLayouts fullProgram (.call "emit" emitArgs) s .unit final ∧
      FieldsAgree final.context {state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} ∧
      CursorScope a final last finish ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      Inputs t (({state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} : LexState).values "s@1319") ∧
      TokenPrefix a t (state.ntok+(if state.nref=0 then 1 else 0)) ∧
      t.frame.read t.state "i@1393" = c.frame.read c.state "i@1393" ∧
      Inputs t [("bad_col@1360",u32 bad)] ∧
      final.context.read "bad_col" = .ok (Val.nat .u32 bad) ∧
      machineRead final.context final.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)) ∧
      final.context.reservations.any (fun r => r.1 == "toks") = false ∧
      LiveFrame scanLineFn t ∧ Source a t ∧ Tokens a t := by
  obtain ⟨slots,bundle⟩ := scan_state_bundle live
  have holds := bundle.holds inputs
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have rank := live.callers caller member
    change 3 < callRank caller.frame.function at rank
    omega
  let callee := Lexer.emitEntry a c slots kind first last col
  have ready : FrameReady LaserFragment.fn_933 callee := emit_ready a c slots state kind first last col bundle holds live.fresh currentRank ranks
  obtain ⟨actual,actualRead,agree⟩ := fields_record fields
  have actualMachine : machineRead s.context s.loans "s" = .ok (.record actual) := by
    simp only [machineRead,(Bool.or_eq_false_iff.mp header.caller.state).2,Bool.false_eq_true,↓reduceIte,actualRead]
  let entry := emitScope s a actual kind first last col
  have readable := buffer_readable (context_read_of_machine_read tokensRead)
  have data : EmitFieldsData a entry state actual kind first last col := by
    refine ⟨?_,by rfl,agree,by rfl,by rfl,by rfl,by rfl,by rfl⟩
    simp [entry,emitScope,calleeScope,callEntry,machineRead,Surface.Context.read,List.find?,readable,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨stopped,middle,body,calleeFrame,calleeCallers,calleeEffect,afterInputs,afterPrefix,sourceBody,calleeShared,recordRead,recordAgree⟩ :=
    emit_callee_joint callees a callee entry state actual kind first last col available ready (emit_tokens tokens)
      bounded prefix_ credit kindBound ordered bound lower upper space (emit_inputs bundle holds) data ⟨shared.1,shared.2.1⟩
  let lastIR := {stopped with callers := callee.callers}
  let resumed : Config := ⟨lastIR.state,c.frame,c.todo,c.callers⟩
  have prepared : prepareCall lexerS3 c [] "emit"
      [.buffer "toks",.value (.local "$callArgument422"),.value (.local "$callArgument423"),.value (.local "$callArgument424"),
        .value (.local "$callArgument429"),.inout (LexState.names "s@1319")] = .ok {callee with todo := [.stmt LaserFragment.fn_933.body]} := by
    apply emit_call_prepared a c slots _ _ _ _ kind first last col
      (arguments ("$callArgument422",u32 kind) (by simp [ScanSplit.Commit.args]))
      (arguments ("$callArgument423",u64 first) (by simp [ScanSplit.Commit.args]))
      (arguments ("$callArgument424",u64 last) (by simp [ScanSplit.Commit.args])) ?_ tokens bundle (fun b hb => (live.bounds b hb).1) currentRank ranks
    simpa only [colEq] using arguments ("$callArgument429",u64 (first-state.base+1)) (by simp [ScanSplit.Commit.args])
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
  have checked : Checked lexerS3 a Scan.emissionStatement c .normal [] resumed :=
    call_body_checked prepared rfl rfl body returnStep rfl rfl rfl rfl
  have effect : Effect LaserFragment.fn_933 callee lastIR
      (TokenRange a state.ntok (if state.nref=0 then 1 else 0)) ["s@989.ntok"] :=
    ⟨calleeEffect.1,rfl,calleeEffect.2.2⟩
  have afterBundle := (emit_bundle (a := a) (kind := kind) (begin := first) (finish := last) (col := col) bundle).after calleeFrame effect.2.2.1
  have grows : c.state.nextCell ≤ resumed.state.nextCell := by
    have grow := effect.2.2.1
    change c.state.nextCell+40 ≤ stopped.state.nextCell at grow
    change c.state.nextCell ≤ stopped.state.nextCell
    omega
  have callerBundle : StateBundle resumed "s@1319" slots := bundle.after rfl grows
  have callerInputs := callerBundle.inputs (afterBundle.holds afterInputs)
  have callerEffect := emit_effect_restored a c resumed lastIR slots state kind first last col
    (if state.nref=0 then 1 else 0) live bundle inputs callerInputs rfl rfl rfl effect
  have cursor := ScanSplit.Commit.cursor_preserved a c resumed lastIR slots kind first last col
    (if state.nref=0 then 1 else 0) state.ntok live bundle rfl rfl effect
  have afterBad : Inputs resumed [("bad_col@1360",u32 bad)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact (callerEffect.2.2.2.2.2.2.2.1 "bad_col@1360" (by rw [Scan.scan_readonly]; simp [Scan.scanReadonly]) (by simp)).trans (badInput ("bad_col@1360",u32 bad) (by simp))
  let returnedRecord := if state.nref=0 then updatedFields actual "ntok" (Val.nat .size (state.ntok+1)) else actual
  let final := emitReturned s middle.context.heap returnedRecord
  have copy : copyOut s.context middle.context [("s","s")] = .ok final.context := by
    simp [copyOut,callExit,recordRead,returnedRecord,final,emitReturned,List.foldlM,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have sourceCall : ExprPath fullLayouts fullProgram (.call "emit" emitArgs) s .unit final :=
    ExprPath.callNormal (fn := emit) rfl
      (emit_arguments tokensRead kindRead firstRead header.cursor column actualMachine
        (Bool.or_eq_false_iff.mp header.caller.state).1 free) sourceBody copy
  have finalFields : FieldsAgree final.context {state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} :=
    fields_of_lookup (read_set_record _ _ _) recordAgree
  have other : ∀ name, name ≠ "s" → machineRead final.context final.loans name = machineRead s.context s.loans name := by
    intro name different
    simp only [final,emitReturned,machineRead,read_set_other _ _ _ _ different,read_heap]
  have badFinal : final.context.read "bad_col" = .ok (Val.nat .u32 bad) :=
    (read_set_other _ _ _ _ (by decide : "bad_col" ≠ "s")).trans badRead
  have memory : resumed.state.mem = final.context.heap.mem := calleeShared.1
  have init : resumed.state.initialized = final.context.heap.initialized := calleeShared.2.1
  have srcFinal : Source a resumed := source_of_immutable src rfl callerEffect.2.2.2.2.2.1 checked.immutable
  have finalBuffer := (other "b" (by decide)).trans header.view.read
  have finalHeader : CursorScope a final last finish :=
    ⟨SourceView.of_shared srcFinal finalBuffer init, (other "i" (by decide)).trans header.cursor,
      (other "end" (by decide)).trans header.limit,header.writeCursor,
      ⟨header.caller.state,header.caller.column,header.caller.kind⟩,header.locals⟩
  have wholeShared : SharedStateAgree scanLineFn c.frame resumed.state final.context :=
    ⟨memory,init,state_inouts finalFields badFinal (callerInputs.join afterBad)⟩
  exact ⟨resumed,final,checked,callerEffect,sourceCall,finalFields,finalHeader,wholeShared,callerInputs,
    afterPrefix,cursor,afterBad,badFinal,(other "toks" (by decide)).trans tokensRead,free,
    live.after rfl rfl grows effect.2.2.2.1,srcFinal,
    tokens_of_immutable tokens rfl callerEffect.2.2.2.2.2.1 checked.immutable⟩

#print axioms emit_call_joint
end S6.ScanLine
