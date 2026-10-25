import Validator.Showcase.LexerLeaf.Scanners.TemplateAtomic

/-!
[inferred] Successful tracked certificates imply checked template control paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — composition with evolving scratch and fresh call cells.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c : Config} {env env' : Env × Depths} {start limit scratch slots committed : Nat}

theorem template_exec_sound (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tail : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed) (hl : limit ≤ a.n)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : TemplateRelation a before scratch slots c.frame c.state env.2) (scope : c.callers = before.callers)
    (agree : Agrees c.frame c.state env.1)
    (run : templateExec a before.state.mem start limit scratch slots env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack flow c t := by
  apply execTrackedControl_scoped_sound lexerS3 a before.callers _ (TemplateRelation a before scratch slots)
    (fun h rel => template_relation_local h rel) ?_ stmt c shape distinct agree rel scope
    (template_lengths (template_relation_source source rel) (template_relation_tokens tokens rel)) run
  intro stmt env env' flow d shape distinct agree rel scope lens executed
  rcases bind_ok.mp executed with ⟨action,ha,executed⟩
  have decoded : templateDecode stmt = some action := by
    cases he : templateDecode stmt <;> simp_all [Option.toExcept]
  have he := template_decode_some decoded
  rw [← he]
  exact template_action_sound source tokens live tail prefixTokens hl shape distinct rel scope agree action executed

#print axioms template_exec_sound
end Validator.Showcase.FragmentV1.Lexer.Scanners
