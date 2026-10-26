import S4Shape.V2.ScanJoint.SitesEmitTrace

-- @ref LLP 0002.003#118-s4-the-route — execute V2 scan's literal emit call directly, preserving actual safe execution and complete caller effects without a total caller-cell map.
namespace S4Shape.V2.ScanJoint.Sites.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
open S4Shape.V2.RootMemory S4Shape.V2.RootMemory.DirectEmit
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem variant_emit_call (a : EntryInput) (c : Config) (s : LexState) (arg0 arg1 arg2 arg3 : Expr)
    (site : Site) (kind begin finish col available : Nat)
    (live : LiveFrame shapeScan c)
    (tokens : c.frame.buffer "toks" = .ok (tokenBuffer a))
    (bufferDistinct : distinct (c.frame.buffers.map (·.name)) = true)
    (storage : InputContract lexerS3 a memory)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (s.values "s@1319"))
    (eval0 : eval c.frame c.state arg0 = .ok (u32 kind))
    (eval1 : eval c.frame c.state arg1 = .ok (u64 begin))
    (eval2 : eval c.frame c.state arg2 = .ok (u64 finish))
    (eval3 : eval c.frame c.state arg3 = .ok (u64 col))
    (arg0Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg0 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg1Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg1 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg2Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg2 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg3Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg3 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (todo : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
      .inout (LexState.names "s@1319")] site) :: rest) :
    ∃ t, Nonempty (ByteLockstep.Prefix (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c t) ∧
      LiveFrame shapeScan t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧ t.todo = rest ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@1319") ∧
      (∀ name, name ≠ "s@1319.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      t.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      t.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      ScanProgress.Path shapeProgram a c t ∧
      Effect shapeScan c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@1319.ntok"] ∧
      ScanMemory.Trace c.state t.state (ScanMemory.emitWrites a s kind begin finish col) := by
  let base := {c with todo := rest}
  obtain ⟨slots,bundle⟩ := variant_scan_state_bundle (Split.live_todo live rest)
  have holds := bundle.holds inputs
  have rank : 0 < callRank base.frame.function := by rw [live.function]; decide
  have ancestors : ∀ caller ∈ base.callers, 0 < callRank caller.frame.function := by
    intro caller member
    exact Nat.lt_trans (by decide) (live.callers caller member)
  have prepared := variant_emit_prepared a base slots arg0 arg1 arg2 arg3 kind begin finish col
    eval0 eval1 eval2 eval3 arg0Safe arg1Safe arg2Safe arg3Safe tokens bufferDistinct bundle (fun b member => (live.bounds b member).1) rank ancestors
  let entry := emitEntry a base slots kind begin finish col
  have entryBundle : StateBundle entry "s@989" slots := emit_bundle bundle
  have oldReady := Callee.EmitParent.ready .scan a base slots s kind begin finish col bundle holds live.fresh rank ancestors
  have entryReady : FrameReady shapeEmit entry := Callee.flatEmit_ready "s@1319" bundle oldReady live.fresh
  have entryTokens : entry.frame.buffer "toks" = .ok (tokenBuffer a) := by
    simp [entry,emitEntry,RootMemory.DirectEmit.emitCallee,RootMemory.DirectEmit.emitFrame,Frame.buffer,tokenBuffer,Option.toExcept]
  obtain ⟨emitted⟩ := body_run a entry s kind begin finish col available entryReady entryTokens storage bounds
    (emit_inputs bundle holds)
  let resumed : Config := ⟨emitted.exit.state,c.frame,rest,c.callers⟩
  have returns : returnValues emitted.exit [] = .ok (.next resumed) := by
    have frame := emitted.effect.1
    have stack := emitted.effect.2.1
    have arity : ([] : List Value).length = emitted.exit.frame.results.length := by rw [frame]; rfl
    have typed : (emitted.exit.frame.results.zip []).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
    have returnStep := Validator.Showcase.FragmentV1.return_frame emitted.exit.frame (⟨c.frame,rest,[]⟩ : Caller) c.callers
      emitted.exit.state emitted.exit.state emitted.exit.todo [] arity typed rfl
    have stackEq : emitted.exit.callers = (⟨c.frame,rest,[]⟩ : Caller) :: c.callers := by
      simpa only [entry,emitEntry,RootMemory.DirectEmit.emitCallee,base] using stack
    change returnValues {emitted.exit with callers := (⟨c.frame,rest,[]⟩ : Caller) :: c.callers} [] =
      .ok (.next resumed) at returnStep
    rw [← stackEq] at returnStep
    exact returnStep
  let setup : Callee.CallSetup shapeProgram shapeEmit c entry :=
    ⟨[],"emit",[.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
      .inout (LexState.names "s@1319")],site,rest,todo,rfl,prepared⟩
  have safePath := ScanJoint.call_path setup emitted.checked.segment emitted.checked.safe emitted.checked.immutable returns
  have path := CallLockstep.call_path shapeProgram c (RootMemory.DirectEmit.emitCallee a base slots kind begin finish col)
    emitted.exit resumed [] "emit" [.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
      .inout (LexState.names "s@1319")] site rest shapeEmit.body [] emitted.checked.count todo prepared rfl
    emitted.checked.segment returns
  have grown : c.state.nextCell ≤ emitted.exit.state.nextCell := by
    have bound := emitted.effect.2.2.1
    change c.state.nextCell+12 ≤ emitted.exit.state.nextCell at bound
    omega
  have afterBundle := entryBundle.after emitted.effect.1 emitted.effect.2.2.1
  have afterHolds := afterBundle.holds emitted.values
  have resumedBundle : StateBundle resumed "s@1319" slots := bundle.after rfl grown
  have resumedInputs := resumedBundle.inputs afterHolds
  have callerLive : LiveFrame shapeScan resumed := live.after rfl rfl grown emitted.effect.2.2.2.1
  have effects := emit_effect_restored a base resumed emitted.exit slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) (Split.live_todo live _) bundle inputs resumedInputs rfl rfl rfl emitted.effect
  have bytes : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state resumed.state :=
    CallLockstep.effect_bytes effects.1
  have trace := ScanMemory.call_trace setup
    (ScanMemory.variant_emit_trace_storage entryReady entryTokens storage bounds (emit_inputs bundle holds) emitted.checked.segment) returns
  refine ⟨resumed,⟨⟨_,path,bytes⟩⟩,callerLive,rfl,rfl,rfl,resumedInputs,effects.2,?_,?_,safePath,effects.1,trace⟩
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,emitEntry,RootMemory.DirectEmit.emitCallee,RootMemory.DirectEmit.emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.memory
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,emitEntry,RootMemory.DirectEmit.emitCallee,RootMemory.DirectEmit.emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.initialized

#print axioms variant_emit_call
end S4Shape.V2.ScanJoint.Sites.Emit
