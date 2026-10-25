import Validator.Showcase.LexerCore.EmitEffect
import Validator.Showcase.LexerCore.MemoryFacts

/-!
[observed] The sole emit boundary is lexer.lsr:185 in fn_934.
[inferred] Its scalar resource premises are established by token classification
and cursor progress; the state root and checked return are discharged here.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — spend one token credit only when emission is enabled.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def emissionStatement : Stmt := .call [] "emit"
  [.buffer "toks",.value (.local "$callArgument422"),.value (.local "$callArgument423"),
    .value (.local "$callArgument424"),.value (.local "$callArgument429"),
    .inout (LexState.names "s@1319")] ⟨"lexer.lsr",185,5,[]⟩

def emissionSites : Stmt → List Stmt
  | .seq left right => emissionSites left ++ emissionSites right
  | .ite prep _ yes no => emissionSites prep ++ emissionSites yes ++ emissionSites no
  | .while prep _ _ body => emissionSites prep ++ emissionSites body
  | .call dst "emit" args site => [.call dst "emit" args site]
  | _ => []

 theorem emission_site_frozen : emissionSites LaserFragment.fn_934.body = [emissionStatement] := rfl

 theorem emission_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (s : LexState)
    (kind begin finish col available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (stateInputs : Inputs c (s.values "s@1319"))
    (arguments : Inputs c [("$callArgument422",u32 kind),("$callArgument423",u64 begin),
      ("$callArgument424",u64 finish),("$callArgument429",u64 col)])
    (source : Source a c) (tokens : Tokens a c) (pool : Pool a c)
    (bounded : s.Bounded a) (tokPrefix : TokenPrefix a c s.ntok)
    (credit : Credit a s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ a.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available) :
    let used := if s.nref = 0 then 1 else 0
    ∃ t, Checked lexerS3 a emissionStatement c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      Effect LaserFragment.fn_934 c t (TokenRange a s.ntok used) ["s@1319.ntok"] ∧
      Inputs t (LexState.values "s@1319" ({ s with ntok := s.ntok+used } : LexState)) ∧
      TokenPrefix a t (s.ntok+used) ∧ Credit a (s.ntok+used) (available-used) ∧
      Source a t ∧ Tokens a t ∧ Pool a t ∧
      (s.nref = 0 → readToken t.state.mem a.tokens s.ntok =
        ⟨BitVec.ofNat 32 begin,BitVec.ofNat 32 finish,BitVec.ofNat 32 s.line,
          BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind⟩) := by
  dsimp only
  obtain ⟨slots,bundle⟩ := scan_state_bundle live
  obtain ⟨t,checked,afterLive,frame,callers,afterInputs,afterPrefix,afterCredit,record,stopped,state,effect⟩ :=
    emit_call_checked a helpers c slots s "$callArgument422" "$callArgument423" "$callArgument424" "$callArgument429"
      ⟨"lexer.lsr",185,5,[]⟩ kind begin finish col available live bundle stateInputs arguments tokens bounded
      tokPrefix credit kindBound ordered finishBound colLower colUpper space
  have callerEffect := emit_effect_restored a c t stopped slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) live bundle stateInputs afterInputs frame callers state effect
  have initialized := callerEffect.2.2.2.2.2.1
  exact ⟨t,checked,afterLive,callerEffect,afterInputs,afterPrefix,afterCredit,
    source_of_immutable source frame initialized checked.immutable,
    tokens_of_immutable tokens frame initialized checked.immutable,
    pool_of_immutable pool frame initialized checked.immutable,record⟩

#print axioms emission_site_frozen
#print axioms emission_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
