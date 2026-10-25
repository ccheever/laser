import Validator.Showcase.LexerCore.ScanLocal
import Validator.Showcase.LexerCore.Effects
import Validator.Showcase.LexerCore.Rules.LocalRestrict
import Validator.Showcase.LexerCore.Rules.Pure

/-!
[inferred] Lift a verified finite scalar certificate to the live scan context.
The cursor and all contractual state fields are protected by scanKeep.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — invariant-preserving scalar prefixes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
variable {start : Nat}

 theorem scalar_checked (a : EntryInput) (c : Config) (stmt : Stmt)
    (initial current : LexState) (finish cursor available : Nat) (env env' : Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (inputs : Inputs c env)
    (executed : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧ t.frame = c.frame ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧ Symbolic.Agrees t.frame t.state env' := by
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a stmt c live.shape live.distinct
    (agrees_of_inputs inputs) (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have localParams := effect.restrict (smaller := LaserFragment.fn_934.params.flatMap paramNames) (by
    intro name member
    rw [scan_readonly] at member
    exact List.mem_append_left _ member)
  exact ⟨t,checked,frame,live.local frame callers effect,invariant_of_local inv frame effect,
    effect_of_local live frame callers localParams,agree⟩

#print axioms scalar_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
