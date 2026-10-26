import S4Shape.V2.RootMemory.FrozenEmit
import S4Shape.V2.RootJoint.PreparedCalls

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — retain the checked source call prefix together with its existing exact emit model.
namespace S4Shape.V2.RootJoint.CallsEmitSource
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof RootSplit.EofEmit
open RootMemory RootMemory.FrozenEmit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem call (a : EntryInput) (c : Config) (s : LexState) (arg0 arg1 arg2 arg3 : Name)
    (site : Site) (kind begin finish col available : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (callers : c.callers = [])
    (tokens : Tokens a c)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (s.values "s@5117"))
    (eval0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (eval1 : c.frame.read c.state arg1 = .ok (u64 begin))
    (eval2 : c.frame.read c.state arg2 = .ok (u64 finish))
    (eval3 : c.frame.read c.state arg3 = .ok (u64 col))
    (todo : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names "s@5117")] site) :: rest) :
    ∃ t, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (SourcePrefix (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c t) ∧
      LiveFrame LaserFragment.fn_935 t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧ t.todo = rest ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@5117") ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@5117.ntok"] ∧
      ImmutablePreserved lexerS3 a c.state.mem t.state.mem ∧
      t.state.mem = (emitModel a c.state s kind begin finish col).mem ∧
      t.state.initialized = (emitModel a c.state s kind begin finish col).initialized := by
  let base := {c with todo := rest}
  obtain ⟨slots,bundle⟩ := root_state_bundle (Split.live_todo live rest)
  have holds := bundle.holds inputs
  have rank : 0 < callRank base.frame.function := by rw [live.function]; decide
  have ancestors : ∀ caller ∈ base.callers, 0 < callRank caller.frame.function := by simp [base,callers]
  have prepared := RootSplit.EofEmit.emit_call_prepared a base slots arg0 arg1 arg2 arg3 kind begin finish col
    eval0 eval1 eval2 eval3 tokens bundle (fun b member => (live.bounds b member).1) rank ancestors
  let entry := Lexer.emitEntry a base slots kind begin finish col
  have entryBundle : StateBundle entry "s@989" slots := RootSplit.EofEmit.emit_bundle bundle
  have entryReady : FrameReady LaserFragment.fn_933 entry :=
    RootSplit.EofEmit.emit_ready a base slots s kind begin finish col bundle holds live.fresh rank ancestors
  have entryTokens : Tokens a entry := RootSplit.EofEmit.emit_tokens tokens
  obtain ⟨emitted⟩ := S4Shape.EmitProof.frozen_run a entry s kind begin finish col available entryReady entryTokens bounds
    (RootSplit.EofEmit.emit_inputs bundle holds)
  let resumed : Config := ⟨emitted.exit.state,c.frame,rest,c.callers⟩
  have returns : returnValues emitted.exit [] = .ok (.next resumed) := by
    have frame := emitted.effect.1
    have stack := emitted.effect.2.1
    have arity : ([] : List Value).length = emitted.exit.frame.results.length := by rw [frame]; rfl
    have typed : (emitted.exit.frame.results.zip []).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
    have returnStep := Validator.Showcase.FragmentV1.return_frame emitted.exit.frame (⟨c.frame,rest,[]⟩ : Caller) c.callers
      emitted.exit.state emitted.exit.state emitted.exit.todo [] arity typed rfl
    have stackEq : emitted.exit.callers = (⟨c.frame,rest,[]⟩ : Caller) :: c.callers := by
      simpa only [entry,Lexer.emitEntry,Lexer.emitCallee,base] using stack
    change returnValues {emitted.exit with callers := (⟨c.frame,rest,[]⟩ : Caller) :: c.callers} [] =
      .ok (.next resumed) at returnStep
    rw [← stackEq] at returnStep
    exact returnStep
  have path := CallLockstep.call_path lexerS3 c (Lexer.emitCallee a base slots kind begin finish col)
    emitted.exit resumed [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names "s@5117")] site rest LaserFragment.fn_933.body [] emitted.checked.count todo prepared rfl
    emitted.checked.segment returns
  have grown : c.state.nextCell ≤ emitted.exit.state.nextCell := by
    have bound := emitted.effect.2.2.1
    change c.state.nextCell+40 ≤ emitted.exit.state.nextCell at bound
    omega
  have afterBundle := entryBundle.after emitted.effect.1 emitted.effect.2.2.1
  have afterHolds := afterBundle.holds emitted.values
  have resumedBundle : StateBundle resumed "s@5117" slots := bundle.after rfl grown
  have resumedInputs := resumedBundle.inputs afterHolds
  have callerLive : LiveFrame LaserFragment.fn_935 resumed := live.after rfl rfl grown emitted.effect.2.2.2.1
  have effects := RootSplit.EofEmit.emit_effect_restored a base resumed emitted.exit slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) (Split.live_todo live _) bundle inputs resumedInputs rfl rfl rfl emitted.effect
  have bytes : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state resumed.state :=
    CallLockstep.effect_bytes effects.1
  let setup : S4Shape.Callee.CallSetup lexerS3 LaserFragment.fn_933 c entry :=
    ⟨[],"emit",[.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names "s@5117")],site,rest,todo,rfl,prepared⟩
  have checkedPrefix := S4Shape.Callee.call_prefix setup emitted.checked.segment
    emitted.checked.safe emitted.checked.immutable returns
  refine ⟨resumed,checkedPrefix,⟨⟨_,path,bytes⟩⟩,callerLive,rfl,rfl,rfl,resumedInputs,effects.2,effects.1,?_,?_,?_⟩
  · simpa only [resumed,entry,base,Lexer.emitEntry,Lexer.emitCallee,Lexer.emitState,State.setCell] using emitted.checked.immutable
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,Lexer.emitEntry,Lexer.emitCallee,Lexer.emitState,State.setCell,emitModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.memory
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,Lexer.emitEntry,Lexer.emitCallee,Lexer.emitState,State.setCell,emitModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.initialized

#print axioms call
end S4Shape.V2.RootJoint.CallsEmitSource
