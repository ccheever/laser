import Validator.Showcase.LexerCore.Rules.Symbolic

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] Symbolic annotation checks retain their original failure site.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — invariants are checked, never assumed.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic

def clauses (env : Env) (lengths : Name → EvalM Value) : List Clause → EvalM (Option Site)
  | [] => pure none
  | c::cs => do
    if ← (eval env lengths c.proposition >>= Value.asBool) then clauses env lengths cs
    else pure (some c.site)

theorem clauses_sound (agree : Agrees f s env)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval f s (.len n))) (cs : List Clause) :
    Sound (clauses env lengths cs) (checkClauses f s cs) := by
  induction cs with
  | nil => exact .refl _
  | cons c cs ih =>
    apply ((eval_sound agree lens c.proposition).bind (fun _ => .refl _)).bind
    intro flag
    cases flag
    · exact .refl _
    · exact ih

end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
