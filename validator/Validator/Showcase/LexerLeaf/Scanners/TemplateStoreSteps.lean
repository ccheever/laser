import Validator.Showcase.LexerLeaf.Scanners.TemplateLoadSteps

/-!
[inferred] Brace updates write a single initialized frame and preserve all other frames.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — tracked token depth stores.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c : Config} {env : Env} {model : Depths} {i : Nat} {depth : BitVec 32}

theorem template_check_step (tokens : Tokens a before) (source : Source a before)
    (tail : TemplateTail a committed scratch slots)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i)
    (lo : scratch ≤ i) (hi : i < scratch+slots) (check : Check) :
    Checked lexerS3 a (.checkAccess "toks" index ["start"] true check) c .normal [] c := by
  have tokensC := template_relation_tokens tokens rel
  have sourceC := template_relation_source source rel
  have actual : (FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  have hcap : i < a.tokenCapacity := by have hc := tail.2.1; omega
  have lookup : tokenLookup a "toks" i "start" = .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0) := by
    simp [tokenLookup,hcap,tokenLayout,tokenField,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact checked_checkAccess_one lexerS3 a c ((token_lookup_sound tokensC).address c.state _ _ _ _ _ _ _ actual lookup)

theorem template_store_step (tokens : Tokens a before) (source : Source a before)
    (tail : TemplateTail a committed scratch slots)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i)
    (value : Symbolic.eval env (templateLengths a) valueExpr = .ok (.bits .w32 depth))
    (lo : scratch ≤ i) (hi : i < scratch+slots) (known : model (i-scratch) = some oldDepth) (check : Check) :
    ∃ t, Checked lexerS3 a (.store "toks" index "start" valueExpr check) c .normal [] t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state (setDepth model (i-scratch) depth) ∧
      Agrees t.frame t.state env := by
  have tokensC := template_relation_tokens tokens rel
  have sourceC := template_relation_source source rel
  have actual : (FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  have actualValue := eval_sound agree (template_lengths sourceC tokensC) valueExpr _ value
  have hcap : i < a.tokenCapacity := by have hc := tail.2.1; omega
  have lookup : tokenLookup a "toks" i "start" = .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0) := by
    simp [tokenLookup,hcap,tokenLayout,tokenField,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have sound := token_lookup_sound tokensC
  have immutable := sound.immutable c.state "toks" i "start" _ _ _ (.bits .w32 depth) lookup (by rfl)
  let state := storedState c.state (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0) (.bits .w32 depth) check.site
  let t := {c with state := state}
  have path : Checked lexerS3 a (.store "toks" index "start" valueExpr check) c .normal [] t :=
    checked_store lexerS3 a c (sound.address c.state _ _ _ _ _ _ _ actual lookup) actualValue (by rfl)
      (sound.allowed c.state _ _ _ _ _ _ check.site lookup) immutable
  have byte : ByteEffect (TokenRange a i 1) c.state t.state := depth_store_byte a c.state i depth check.site (token_nowrap tokensC) hcap
  have effect : AllocEffect lexerS3 a templateProtected (TokenRange a scratch slots) c.frame c.state t.state := by
    refine ⟨Nat.le_refl _,(fun _ _ _ => rfl),(fun _ _ => rfl),(fun _ fresh _ hx => fresh _ hx),
      byte.weaken (tokenRange_subset lo hi),immutable⟩
  have frames : FramesAgree a scratch slots t (setDepth model (i-scratch) depth) := by
    have he : scratch+(i-scratch) = i := by omega
    have old := (template_relation_frames rel (i-scratch) oldDepth known).2.1
    rw [he] at old
    apply framesAgree_update c t (template_relation_frames rel) (by omega) (token_nowrap tokensC) tail.2.1
    · simpa only [he] using byte
    · intro off hoff
      rw [he]
      exact byte.2.1 _ (old off hoff)
    · simpa only [he] using depth_store_read a c.state i depth check.site
  refine ⟨t,path,rfl,template_relation_of_step rel rfl effect frames,?_⟩
  exact agree

#print axioms template_check_step
#print axioms template_store_step
end Validator.Showcase.FragmentV1.Lexer.Scanners
