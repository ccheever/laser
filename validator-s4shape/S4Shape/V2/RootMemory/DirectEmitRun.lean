import S4Shape.V2.RootMemory.DirectEmitEffect
import S4Shape.V2.RootMemory.CallLockstep

-- @ref LLP 0002.003#118-s4-the-route — invoke the proved literal emit body directly, retaining caller reads without a total cell renaming.
namespace S4Shape.V2.RootMemory.DirectEmit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Only the contract's storage geometry is needed by the existing store
soundness rule. Its UTF-8 and pool byte premises may use the frozen memory. -/
theorem body_run (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (ready : FrameReady shapeEmit c) (tokens : c.frame.buffer "toks" = .ok (tokenBuffer a))
    (storage : InputContract lexerS3 a memory)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (emitEnv kind begin finish col s)) :
    Nonempty (EmitRun shapeProgram shapeEmit a c s (flatModel a c.state s kind begin finish col)) := by
  let view := {c with state := {c.state with mem := memory}}
  have tokenView : V2.EmitProof.VTokens a view := ⟨by rw [input_contract_eq]; exact storage,tokens⟩
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := flat_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  have shape : c.frame.bindings.map (·.decl) = flatLocals := ready.2.2.1.trans S4Shape.V2.emit_locals
  obtain ⟨t,path,_,rel,agree⟩ := execStores_sound shapeProgram a c (tokenLookup a)
    (V2.EmitProof.token_lookup_v (before := view) tokenView) c shape ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (V2.EmitProof.token_lengths_v (c := view) tokenView) run
  have checked : Checked shapeProgram a shapeEmit.body c .returned [] t := by
    simpa only [S4Shape.V2.emit_body,exitOf,valuesOf] using path
  have byte : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state
      (flatModel a c.state s kind begin finish col) := by
    by_cases zero : s.nref = 0
    · simp only [zero,ite_true,flatModel]
      exact storeToken_effect (V2.EmitProof.token_nowrap_v tokenView)
        (by have := havailable zero; have := credit.2; have := credit.1; omega)
    · simp only [zero,ite_false,flatModel]
      exact ByteEffect.refl _ _
  have effect := effect_of_store ready (segment_callers path.segment) rel byte (mutable := ["s@989.ntok"])
    (by
      intro name member unmodified
      have ne : name ≠ "s@989.ntok" := by simpa only [List.mem_singleton] using unmodified
      rw [S4Shape.V2.emit_params] at member
      simpa [LaserFragment.fn_933,paramNames,emitProtected,ne] using member)
  refine ⟨⟨t,checked,effect,?_,rel.2.2.1,rel.2.2.2.1⟩⟩
  intro pair member
  exact agree _ _ (envInputs pair member)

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
    ∃ t, Nonempty (ByteLockstep.Prefix (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c t) ∧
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
  have prepared := emit_call_prepared a base slots arg0 arg1 arg2 arg3 kind begin finish col
    eval0 eval1 eval2 eval3 arg0Safe arg1Safe arg2Safe arg3Safe tokens bufferDistinct bundle (fun b member => (live.bounds b member).1) rank ancestors
  let entry := emitEntry a base slots kind begin finish col
  have entryBundle : StateBundle entry "s@989" slots := emit_bundle bundle
  have entryReady : FrameReady shapeEmit entry :=
    emit_ready a base slots s kind begin finish col bundle holds live.fresh rank ancestors
  have entryTokens : entry.frame.buffer "toks" = .ok (tokenBuffer a) := by
    simp [entry,emitEntry,emitCallee,emitFrame,Frame.buffer,tokenBuffer,Option.toExcept]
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
      simpa only [entry,emitEntry,emitCallee,base] using stack
    change returnValues {emitted.exit with callers := (⟨c.frame,rest,[]⟩ : Caller) :: c.callers} [] =
      .ok (.next resumed) at returnStep
    rw [← stackEq] at returnStep
    exact returnStep
  have path := CallLockstep.call_path shapeProgram c (emitCallee a base slots kind begin finish col)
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
  have effects := emit_effect_restored a base resumed emitted.exit slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) (Split.live_todo live _) bundle inputs resumedInputs rfl rfl rfl emitted.effect
  have bytes : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state resumed.state :=
    CallLockstep.effect_bytes effects.1
  refine ⟨resumed,⟨⟨_,path,bytes⟩⟩,callerLive,rfl,rfl,rfl,resumedInputs,effects.2,?_,?_⟩
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,emitEntry,emitCallee,emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.memory
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,base,emitEntry,emitCallee,emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.initialized

#print axioms body_run
#print axioms call
end S4Shape.V2.RootMemory.DirectEmit
