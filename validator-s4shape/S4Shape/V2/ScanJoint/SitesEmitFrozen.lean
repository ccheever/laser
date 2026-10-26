import S4Shape.V2.ScanJoint.SitesEmitFrozenEffect

-- @ref LLP 0002.003#118-s4-the-route — execute the frozen emit from its actual scan caller, retaining the initialized prefix and ordered stores of the same callee run.
namespace S4Shape.V2.ScanJoint.Sites.Emit.Frozen
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open Simple S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 400000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem call (a : EntryInput) (c : Config) (s : LexState)
    (kind begin finish col available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inputs : Inputs c (s.values "s@1319"))
    (args : Inputs c [("$callArgument422",u32 kind),("$callArgument423",u64 begin),
      ("$callArgument424",u64 finish),("$callArgument429",u64 col)])
    (tokens : Tokens a c) (bounded : s.Bounded a) (prefix_ : TokenPrefix a c s.ntok)
    (credit : Credit a s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ a.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available)
    (todo : c.todo = .stmt Scan.emissionStatement :: rest) :
    ∃ t, ScanProgress.Path lexerS3 a c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      Effect LaserFragment.fn_934 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@1319.ntok"] ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@1319") ∧
      TokenPrefix a t (s.ntok+(if s.nref = 0 then 1 else 0)) ∧
      (∀ name, name ≠ "s@1319.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      t.todo = rest ∧ ScanMemory.Trace c.state t.state (ScanMemory.emitWrites a s kind begin finish col) := by
  let base := {c with todo := rest}
  obtain ⟨slots,bundle⟩ := scan_state_bundle (Split.live_todo live rest)
  have holds := bundle.holds inputs
  have rank : 0 < callRank base.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ base.callers, 0 < callRank saved.frame.function := by
    intro saved member
    exact Nat.lt_trans (by decide) (live.callers saved member)
  have prepared := emit_call_prepared a base slots "$callArgument422" "$callArgument423" "$callArgument424" "$callArgument429"
    kind begin finish col (args ("$callArgument422",u32 kind) (by simp))
    (args ("$callArgument423",u64 begin) (by simp)) (args ("$callArgument424",u64 finish) (by simp))
    (args ("$callArgument429",u64 col) (by simp))
    tokens bundle (fun b member => (live.bounds b member).1) rank ranks
  let entry := Validator.Showcase.FragmentV1.Lexer.emitEntry a base slots kind begin finish col
  have ready : FrameReady LaserFragment.fn_933 entry :=
    emit_ready a base slots s kind begin finish col bundle holds live.fresh rank ranks
  have entryInputs : Inputs entry (Simple.emitEnv kind begin finish col s) := Validator.Showcase.FragmentV1.Lexer.emit_inputs bundle holds
  have entryTokens : Tokens a entry := emit_tokens tokens
  obtain ⟨exit_,values,stopped,count,segment,post,safe,immutable⟩ :=
    (helper_summaries a).emit entry s kind begin finish col available LaserFragment.fn_933 emit_lookup
      entry ⟨rfl,⟨rfl,ready⟩,entryTokens,bounded,prefix_,credit,kindBound,ordered,finishBound,colLower,colUpper,space,entryInputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    obtain ⟨rfl,effect,afterInputs,afterPrefix,afterCredit,record⟩ := post
    let resumed : Config := ⟨stopped.state,c.frame,rest,c.callers⟩
    have returned : returnValues stopped [] = .ok (.next resumed) := by
      have arity : ([] : List Value).length = stopped.frame.results.length := by rw [effect.1]; rfl
      have typed : (stopped.frame.results.zip []).all (fun (ty,v) => ty.accepts v) = true := by rw [effect.1]; rfl
      have actual := return_frame stopped.frame (⟨c.frame,rest,[]⟩ : Caller) c.callers stopped.state stopped.state stopped.todo [] arity typed rfl
      have stack : stopped.callers = (⟨c.frame,rest,[]⟩ : Caller) :: c.callers := by
        simpa only [entry,Validator.Showcase.FragmentV1.Lexer.emitEntry,emitCallee,base] using effect.2.1
      change returnValues {stopped with callers := (⟨c.frame,rest,[]⟩ : Caller) :: c.callers} [] = .ok (.next resumed) at actual
      rwa [←stack] at actual
    let setup : Callee.CallSetup lexerS3 LaserFragment.fn_933 c entry :=
      ⟨[],"emit",[.buffer "toks",.value (.local "$callArgument422"),.value (.local "$callArgument423"),
        .value (.local "$callArgument424"),.value (.local "$callArgument429"),.inout (LexState.names "s@1319")],
        ⟨"lexer.lsr",185,5,[]⟩,rest,todo,rfl,prepared⟩
    have path := call_path setup segment safe immutable returned
    have entryBundle : StateBundle entry "s@989" slots := Validator.Showcase.FragmentV1.Lexer.emit_bundle bundle
    have afterBundle := entryBundle.after effect.1 effect.2.2.1
    have afterHolds := afterBundle.holds afterInputs
    have grown : c.state.nextCell ≤ stopped.state.nextCell := by
      have next := effect.2.2.1
      change c.state.nextCell+40 ≤ stopped.state.nextCell at next
      omega
    have resumedBundle : StateBundle resumed "s@1319" slots := bundle.after rfl grown
    have resumedInputs := resumedBundle.inputs afterHolds
    have callerLive : LiveFrame LaserFragment.fn_934 resumed := live.after rfl rfl grown effect.2.2.2.1
    have effects := emit_effect_restored a base resumed stopped slots s kind begin finish col
      (if s.nref = 0 then 1 else 0) (Split.live_todo live _) bundle inputs resumedInputs rfl rfl rfl effect
    have bounds : EmitBounds a s kind begin finish col available :=
      ⟨tokens.1.1.1,tokens.1.1.2.2.1,bounded,credit,kindBound,ordered,finishBound,colLower,colUpper,space⟩
    have trace := ScanMemory.call_trace setup (ScanMemory.frozen_emit_trace ready entryTokens bounds entryInputs segment) returned
    exact ⟨resumed,path,callerLive,effects.1,resumedInputs,afterPrefix,effects.2,rfl,trace⟩

#print axioms call
end S4Shape.V2.ScanJoint.Sites.Emit.Frozen
