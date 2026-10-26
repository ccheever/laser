import S4Shape.V2.RootMemory.DirectEmitRun
import S4Shape.V2.RootJoint.PreparedCalls

-- @ref LLP 0002.003#118-s4-the-route — retain checked execution and full caller effects from direct literal emit without a total caller-cell map.
namespace S4Shape.V2.RootJoint.CallsEmitRun
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
open RootMemory RootMemory.DirectEmit
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- A completed call exposes exact memory and all caller reads except ntok.
The caller can be the eighty-cell root; its private cells are never mapped. -/
theorem call (a : EntryInput) (c : Config) (s : LexState) (arg0 arg1 arg2 arg3 : Expr)
    (site : Site) (kind begin finish col available : Nat)
    (live : LiveFrame shapeRoot c) (callers : c.callers = [])
    (tokens : c.frame.buffer "toks" = .ok (tokenBuffer a))
    (bufferDistinct : distinct (c.frame.buffers.map (·.name)) = true)
    (storage : InputContract lexerS3 a memory)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (s.values "s@5117"))
    (eval0 : eval c.frame c.state arg0 = .ok (u32 kind))
    (eval1 : eval c.frame c.state arg1 = .ok (u64 begin))
    (eval2 : eval c.frame c.state arg2 = .ok (u64 finish))
    (eval3 : eval c.frame c.state arg3 = .ok (u64 col))
    (arg0Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg0 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg1Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg1 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg2Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg2 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg3Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg3 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (todo : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
      .inout (LexState.names "s@5117")] site) :: rest) :
    ∃ t, Nonempty (S4Shape.Callee.Prefix shapeProgram a c t) ∧
      Effect shapeRoot c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@5117.ntok"] ∧
      Nonempty (ByteLockstep.Prefix (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c t) ∧
      LiveFrame shapeRoot t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧ t.todo = rest ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@5117") ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      t.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      t.state.initialized = (flatModel a c.state s kind begin finish col).initialized := by
  let base := {c with todo := rest}
  obtain ⟨slots,bundle⟩ := root_state_bundle (Split.live_todo live rest)
  have holds := bundle.holds inputs
  have rank : 0 < callRank base.frame.function := by rw [live.function]; decide
  have ancestors : ∀ caller ∈ base.callers, 0 < callRank caller.frame.function := by simp [base,callers]
  have prepared := DirectEmit.emit_call_prepared a base slots arg0 arg1 arg2 arg3 kind begin finish col
    eval0 eval1 eval2 eval3 arg0Safe arg1Safe arg2Safe arg3Safe tokens bufferDistinct bundle (fun b member => (live.bounds b member).1) rank ancestors
  let entry := DirectEmit.emitEntry a base slots kind begin finish col
  have entryBundle : StateBundle entry "s@989" slots := DirectEmit.emit_bundle bundle
  have entryReady : FrameReady shapeEmit entry :=
    DirectEmit.emit_ready a base slots s kind begin finish col bundle holds live.fresh rank ancestors
  have entryTokens : entry.frame.buffer "toks" = .ok (tokenBuffer a) := by
    simp [entry,DirectEmit.emitEntry,DirectEmit.emitCallee,DirectEmit.emitFrame,Frame.buffer,tokenBuffer,Option.toExcept]
  obtain ⟨emitted⟩ := body_run a entry s kind begin finish col available entryReady entryTokens storage bounds
    (DirectEmit.emit_inputs bundle holds)
  let resumed : Config := ⟨emitted.exit.state,c.frame,rest,c.callers⟩
  have returns : returnValues emitted.exit [] = .ok (.next resumed) := by
    have frame := emitted.effect.1
    have stack := emitted.effect.2.1
    have arity : ([] : List Value).length = emitted.exit.frame.results.length := by rw [frame]; rfl
    have typed : (emitted.exit.frame.results.zip []).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
    have returnStep := Validator.Showcase.FragmentV1.return_frame emitted.exit.frame (⟨c.frame,rest,[]⟩ : Caller) c.callers
      emitted.exit.state emitted.exit.state emitted.exit.todo [] arity typed rfl
    have stackEq : emitted.exit.callers = (⟨c.frame,rest,[]⟩ : Caller) :: c.callers := by
      simpa only [entry,DirectEmit.emitEntry,DirectEmit.emitCallee,base] using stack
    change returnValues {emitted.exit with callers := (⟨c.frame,rest,[]⟩ : Caller) :: c.callers} [] =
      .ok (.next resumed) at returnStep
    rw [← stackEq] at returnStep
    exact returnStep
  have path := CallLockstep.call_path shapeProgram c (DirectEmit.emitCallee a base slots kind begin finish col)
    emitted.exit resumed [] "emit" [.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
      .inout (LexState.names "s@5117")] site rest shapeEmit.body [] emitted.checked.count todo prepared rfl
    emitted.checked.segment returns
  have grown : c.state.nextCell ≤ emitted.exit.state.nextCell := by
    have bound := emitted.effect.2.2.1
    change c.state.nextCell+12 ≤ emitted.exit.state.nextCell at bound
    omega
  have afterBundle := entryBundle.after emitted.effect.1 emitted.effect.2.2.1
  have afterHolds := afterBundle.holds emitted.values
  have resumedBundle : StateBundle resumed "s@5117" slots := bundle.after rfl grown
  have resumedInputs := resumedBundle.inputs afterHolds
  have callerLive : LiveFrame shapeRoot resumed := live.after rfl rfl grown emitted.effect.2.2.2.1
  have effects := DirectEmit.emit_effect_restored a base resumed emitted.exit slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) (Split.live_todo live _) bundle inputs resumedInputs rfl rfl rfl emitted.effect
  have bytes : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state resumed.state :=
    CallLockstep.effect_bytes effects.1
  let setup : S4Shape.Callee.CallSetup shapeProgram shapeEmit c entry :=
    ⟨[],"emit",[.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
      .inout (LexState.names "s@5117")],site,rest,todo,rfl,prepared⟩
  have checkedPrefix := S4Shape.Callee.call_prefix setup emitted.checked.segment
    emitted.checked.safe emitted.checked.immutable returns
  refine ⟨resumed,checkedPrefix,effects.1,⟨⟨_,path,bytes⟩⟩,callerLive,rfl,rfl,rfl,resumedInputs,effects.2,?_,?_⟩
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,DirectEmit.emitEntry,DirectEmit.emitCallee,DirectEmit.emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.memory
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,DirectEmit.emitEntry,DirectEmit.emitCallee,DirectEmit.emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.initialized

#print axioms call
end S4Shape.V2.RootJoint.CallsEmitRun
