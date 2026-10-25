import Validator.Showcase.LexerCore.RootStructural.EmitEffect
import Validator.Showcase.LexerCore.RootStructural.Execution

/-! [inferred] Reuse the unchanged emit summary at a root call site.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — spend explicit newline credit and restore all other root reads.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem root_tokens (h : RootBuffers a c) : Tokens a c := by
  refine ⟨h.1,?_⟩
  simp only [Frame.buffer,h.2,entryBuffers,lexerS3,LaserFragment.program,List.find?_append]
  rfl

theorem root_emit_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (arg0 arg1 arg2 arg3 : Name) (site : Site)
    (kind begin finish col available : Nat) (live : LiveFrame LaserFragment.fn_935 c)
    (stateInputs : Inputs c (s.values "s@5117"))
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 begin),(arg2,u64 finish),(arg3,u64 col)])
    (tokens : Tokens a c) (bounded : s.Bounded a) (tokPrefix : TokenPrefix a c s.ntok)
    (credit : Credit a s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ a.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available) :
    let used := if s.nref = 0 then 1 else 0
    ∃ t, Checked lexerS3 a
      (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),
        .value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok used) ∧
      Inputs t (({s with ntok := s.ntok+used} : LexState).values "s@5117") ∧
      TokenPrefix a t (s.ntok+used) ∧ Credit a (s.ntok+used) (available-used) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) := by
  dsimp only
  obtain ⟨slots,bundle⟩ := RootEmit.root_state_bundle live
  obtain ⟨t,checked,afterLive,frame,callers,afterInputs,afterPrefix,afterCredit,record,stopped,state,effect⟩ :=
    RootEmit.emit_call_checked a helpers c slots s arg0 arg1 arg2 arg3 site kind begin finish col available
      live bundle stateInputs arguments tokens bounded tokPrefix credit kindBound ordered finishBound colLower colUpper space
  have callerEffect := RootEmit.emit_effect_restored a c t stopped slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) live bundle stateInputs afterInputs frame callers state effect
  have reads := RootEmit.emit_read_preserved a c t stopped slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) live bundle stateInputs afterInputs frame callers state effect
  have rootParams : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ≠ "s@5117.ntok" := by
    simp [LaserFragment.fn_935,paramNames]
  have fullEffect : Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) := by
    rcases callerEffect with ⟨frame,callers,next,fresh,bytes,initialized,cells,_,trace⟩
    exact ⟨frame,callers,next,fresh,bytes,initialized,cells,fun n hn _ => reads n (rootParams n hn),trace⟩
  exact ⟨t,checked,fullEffect,afterInputs,afterPrefix,afterCredit,reads⟩

#print axioms root_emit_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
