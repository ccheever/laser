import Validator.Showcase.LexerCore.RootStructural.EmitReady
import Validator.Showcase.LexerCore.RootStructural.EmitInputs
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] The void emit return restores the actual caller frame without a
copy-back step: the eight state fields were borrowed by cell identity. Retain
the helper's exact effect witness for caller-footprint transport.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked return from an inout call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def emitEntry (a : EntryInput) (c : Config) (slots : StateSlots) (kind begin finish col : Nat) : Config :=
  { emitCallee a c slots kind begin finish col with todo := [] }

 theorem emit_call_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (slots : StateSlots) (s : LexState) (arg0 arg1 arg2 arg3 : Name) (site : Site)
    (kind begin finish col available : Nat) (live : LiveFrame LaserFragment.fn_935 c)
    (bundle : StateBundle c "s@5117" slots) (stateInputs : Inputs c (s.values "s@5117"))
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 begin),(arg2,u64 finish),(arg3,u64 col)])
    (tokens : Tokens a c) (bounded : s.Bounded a) (tokPrefix : TokenPrefix a c s.ntok)
    (credit : Credit a s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ a.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available) :
    let used := if s.nref = 0 then 1 else 0
    ∃ t, Checked lexerS3 a
      (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),
        .value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      Inputs t (LexState.values "s@5117" ({ s with ntok := s.ntok+used } : LexState)) ∧
      TokenPrefix a t (s.ntok+used) ∧ Credit a (s.ntok+used) (available-used) ∧
      (s.nref = 0 → readToken t.state.mem a.tokens s.ntok =
        ⟨BitVec.ofNat 32 begin,BitVec.ofNat 32 finish,BitVec.ofNat 32 s.line,
          BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind⟩) ∧
      ∃ stopped, stopped.state = t.state ∧
        Effect LaserFragment.fn_933 (emitEntry a c slots kind begin finish col) stopped
          (TokenRange a s.ntok used) ["s@989.ntok"] := by
  dsimp only
  let used := if s.nref = 0 then 1 else 0
  let entry := emitEntry a c slots kind begin finish col
  have holds := bundle.holds stateInputs
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have rank := live.callers caller member
    change 4 < callRank caller.frame.function at rank
    omega
  have prepared : prepareCall lexerS3 c [] "emit"
      [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
        .inout (LexState.names "s@5117")] =
      .ok { entry with todo := .stmt LaserFragment.fn_933.body :: entry.todo } :=
    emit_call_prepared a c slots arg0 arg1 arg2 arg3 kind begin finish col
      (arguments (arg0,u32 kind) (by simp)) (arguments (arg1,u64 begin) (by simp))
      (arguments (arg2,u64 finish) (by simp)) (arguments (arg3,u64 col) (by simp))
      tokens bundle (fun b hb => (live.bounds b hb).1) currentRank ranks
  have entryBundle : StateBundle entry "s@989" slots := emit_bundle bundle
  let post : Assertion := fun t =>
    LiveFrame LaserFragment.fn_935 t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
    Inputs t (LexState.values "s@5117" ({ s with ntok := s.ntok+used } : LexState)) ∧
    TokenPrefix a t (s.ntok+used) ∧ Credit a (s.ntok+used) (available-used) ∧
    (s.nref = 0 → readToken t.state.mem a.tokens s.ntok =
      ⟨BitVec.ofNat 32 begin,BitVec.ofNat 32 finish,BitVec.ofNat 32 s.line,
        BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind⟩) ∧
    ∃ stopped, stopped.state = t.state ∧ Effect LaserFragment.fn_933 entry stopped
      (TokenRange a s.ntok used) ["s@989.ntok"]
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary lexerS3 a c entry LaserFragment.fn_933 [] "emit"
    [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names "s@5117")] site
    (fun t => t.frame.function = "emit" ∧ Entry LaserFragment.fn_933 entry t ∧ Tokens a t ∧ s.Bounded a ∧
      TokenPrefix a t s.ntok ∧ Credit a s.ntok available ∧ kind ≤ 41 ∧ begin ≤ finish ∧ finish ≤ a.n ∧
      1 ≤ col ∧ col+(finish-begin) ≤ a.n+1 ∧ (s.nref = 0 → 1 ≤ available) ∧
      Inputs t ([("kind@937",u32 kind),("begin@948",u64 begin),("end@961",u64 finish),("col@972",u64 col)] ++ s.values "s@989"))
    (fun vs t => vs = [] ∧ Effect LaserFragment.fn_933 entry t (TokenRange a s.ntok used) ["s@989.ntok"] ∧
      Inputs t (LexState.values "s@989" ({ s with ntok := s.ntok+used } : LexState)) ∧ TokenPrefix a t (s.ntok+used) ∧
      Credit a (s.ntok+used) (available-used) ∧
      (s.nref = 0 → readToken t.state.mem a.tokens s.ntok =
        ⟨BitVec.ofNat 32 begin,BitVec.ofNat 32 finish,BitVec.ofNat 32 s.line,
          BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind⟩)) post prepared
    (helpers.emit entry s kind begin finish col available LaserFragment.fn_933 emit_lookup)
    ⟨rfl,⟨rfl,emit_ready a c slots s kind begin finish col bundle holds live.fresh currentRank ranks⟩,
      emit_tokens tokens,bounded,tokPrefix,credit,kindBound,ordered,finishBound,colLower,colUpper,space,
      emit_inputs bundle holds⟩ (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨rfl,effect,afterInputs,afterPrefix,afterCredit,record⟩
      have frame := effect.1
      have callers := effect.2.1
      have next := effect.2.2.1
      have fresh := effect.2.2.2.1
      let resumed : Config := ⟨t.state,c.frame,c.todo,c.callers⟩
      have returnOk : returnValues { t with todo := rest } [] = .ok (.next resumed) := by
        have arity : ([] : List Value).length = t.frame.results.length := by rw [frame]; rfl
        have typed : (t.frame.results.zip []).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
        have hr := return_frame t.frame (⟨c.frame,c.todo,[]⟩ : Caller) c.callers t.state t.state rest [] arity typed rfl
        simpa only [callers,entry,emitEntry,emitCallee] using hr
      have returned := step_return lexerS3 { t with todo := rest } es [] (.next resumed) values returnOk
      have stepReturn : step lexerS3 t = .next resumed := by simpa only [←pending] using returned
      have afterBundle := entryBundle.after frame next
      have afterHolds := afterBundle.holds afterInputs
      have callerBundle : StateBundle resumed "s@5117" slots := bundle.after rfl (by
        change c.state.nextCell+40 ≤ t.state.nextCell at next
        change c.state.nextCell ≤ t.state.nextCell
        omega)
      have callerInputs := callerBundle.inputs afterHolds
      have callerLive : LiveFrame LaserFragment.fn_935 resumed := live.after rfl rfl (by
        change c.state.nextCell+40 ≤ t.state.nextCell at next
        change c.state.nextCell ≤ t.state.nextCell
        omega) fresh
      exact ⟨resumed,stepReturn,Or.inl rfl,immutable_refl lexerS3 a _,rfl,rfl,
        callerLive,rfl,rfl,callerInputs,afterPrefix,afterCredit,record,t,rfl,effect⟩)
  exact ⟨resumed,checked,hpost⟩

#print axioms emit_call_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
