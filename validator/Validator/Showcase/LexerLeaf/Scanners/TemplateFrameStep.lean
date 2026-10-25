import Validator.Showcase.LexerLeaf.Scanners.TemplateEnv
import Validator.Showcase.LexerLeaf.Scanners.FrameInvoke

/-!
[inferred] Each scratch push composes C1's frame summary with the depth model.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized pushes without inspecting the frame body.
-/
namespace Validator.Showcase.FragmentV1.Hoare

theorem AllocEffect.protect (h : AllocEffect p a names writes f s t)
    (subset : ∀ name ∈ small, name ∈ names) : AllocEffect p a small writes f s t :=
  ⟨h.grows,h.outside,fun name hn => h.params name (subset name hn),h.fresh,h.bytes,h.immutable⟩

end Validator.Showcase.FragmentV1.Hoare

namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c : Config} {env : Env} {model : Depths} {i : BitVec 64} {depth : BitVec 32}

theorem template_frame_step (tokens : Tokens a before) (live : Live before)
    (tail : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (scope : c.callers = before.callers)
    (agree : Agrees c.frame c.state env)
    (hlo : scratch ≤ i.toNat) (hhi : i.toNat < scratch+slots)
    (arg1 arg2 : Name) (site : Site)
    (argIndex : templateRead64 env arg1 = .ok i) (argDepth : templateRead32 env arg2 = .ok depth) :
    ∃ t, Checked lexerS3 a (TemplateAction.frame arg1 arg2 site).stmt c .normal [] t ∧
      t.frame = c.frame ∧ TemplateRelation a before scratch slots t.frame t.state (setDepth model (i.toNat-scratch) depth) ∧
      Agrees t.frame t.state env := by
  have tokensC := template_relation_tokens tokens rel
  have liveC := template_relation_live live scope rel
  have prefixC : TokenPrefix a c committed := tokenPrefix_tail_preserved tokens prefixTokens tail rel.2.1.bytes
  have hi := agree _ _ (read64_ok argIndex)
  have hd := agree _ _ (read32_ok argDepth)
  obtain ⟨ba,hba⟩ := read_binding hi
  obtain ⟨bd,hbd⟩ := read_binding hd
  have hi' : c.frame.read c.state arg1 = .ok (u64 i.toNat) := by simpa only [u64,BitVec.ofNat_toNat,BitVec.setWidth_eq] using hi
  obtain ⟨t,path,hframe,effect,initialized,read,_⟩ := call_frame (readonly := templateProtected ++ env.map Prod.fst)
    tokensC liveC tail hlo hhi prefixC arg1 arg2 ba bd site hba hi' hbd hd
  have localEffect : AllocEffect lexerS3 a templateProtected (TokenRange a scratch slots) c.frame c.state t.state :=
    (effect.protect (fun name hn => List.mem_append_left _ hn)).weaken (tokenRange_subset hlo hhi)
  have frames : FramesAgree a scratch slots t (setDepth model (i.toNat-scratch) depth) := by
    have he : scratch+(i.toNat-scratch) = i.toNat := by omega
    apply framesAgree_update c t (template_relation_frames rel) (by omega) (token_nowrap tokensC) tail.2.1
    · simpa only [he] using effect.bytes
    · simpa only [he] using initialized
    · simpa only [he] using congrArg (fun token => token.start) read
  refine ⟨t,path,hframe,template_relation_of_step rel hframe localEffect frames,?_⟩
  apply agrees_of_protected_reads agree hframe
  intro name hn
  exact effect.params name (List.mem_append_right _ hn)

#print axioms template_frame_step
end Validator.Showcase.FragmentV1.Lexer.Scanners
