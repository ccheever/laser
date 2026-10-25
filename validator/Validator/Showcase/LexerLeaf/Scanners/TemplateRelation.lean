import Validator.Showcase.LexerLeaf.Scanners.TemplateDepths
import Validator.Showcase.LexerLeaf.Scanners.SourceSnapshot

/-!
[inferred] Scratch state is tracked independently of local cells and continuations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — template byte effects and initialized frames.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
open Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c t : Config} {f : Frame} {s u : State}

def templateProtected : List Name := ["start@1450","limit@1463","scratch@1476"]

def TemplateRelation (a : EntryInput) (before : Config) (scratch slots : Nat)
    (f : Frame) (s : State) (model : Depths) : Prop :=
  f = before.frame ∧ AllocEffect lexerS3 a templateProtected (TokenRange a scratch slots) before.frame before.state s ∧
    FramesAgree a scratch slots {before with state := s} model

theorem template_relation_refl (a : EntryInput) (before : Config) (scratch slots : Nat) :
    TemplateRelation a before scratch slots before.frame before.state noDepths :=
  ⟨rfl,AllocEffect.localUpdate (LocalEffect.refl _ _ _),noDepths_agree _ _ _ _⟩

theorem template_relation_local (localEffect : LocalEffect f templateProtected s u)
    (rel : TemplateRelation a before scratch slots f s model) : TemplateRelation a before scratch slots f u model := by
  refine ⟨rel.1,rel.2.1.trans ?_,?_⟩
  · simpa only [rel.1] using (AllocEffect.localUpdate (p := lexerS3) (a := a) (writes := TokenRange a scratch slots) localEffect)
  · simpa only [FramesAgree,Initialized,localEffect.2.1,localEffect.2.2.1] using rel.2.2

theorem template_relation_of_step (rel : TemplateRelation a before scratch slots c.frame c.state old)
    (frame : t.frame = c.frame)
    (effect : AllocEffect lexerS3 a templateProtected (TokenRange a scratch slots) c.frame c.state t.state)
    (frames : FramesAgree a scratch slots t model) : TemplateRelation a before scratch slots t.frame t.state model := by
  refine ⟨frame.trans rel.1,rel.2.1.trans ?_,?_⟩
  · simpa only [rel.1] using effect
  · exact frames

theorem template_relation_of_read (rel : TemplateRelation a before scratch slots c.frame c.state model)
    (frame : t.frame = c.frame) (effect : ReadEffect templateProtected c.frame c.state t.state) :
    TemplateRelation a before scratch slots t.frame t.state model := by
  apply template_relation_of_step rel frame (AllocEffect.of_read (AllocReadEffect.of_read effect))
  have hm : t.state.mem = c.state.mem := effect.1.2.1
  have hi : t.state.initialized = c.state.initialized := effect.1.2.2.1
  simpa only [FramesAgree,Initialized,hm,hi] using rel.2.2

theorem template_relation_source (source : Source a before)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) : Source a c :=
  source_of_effect source rel.1 rel.2.1

theorem template_relation_tokens (tokens : Tokens a before)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) : Tokens a c :=
  tokens_of_effect tokens rel.1 rel.2.1

theorem template_relation_live (live : Live before) (scope : c.callers = before.callers)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) : Live c :=
  live_of_effect live rel.1 scope rel.2.1

theorem template_relation_frames (rel : TemplateRelation a before scratch slots c.frame c.state model) :
    FramesAgree a scratch slots c model := rel.2.2

theorem template_relation_source_same (source : Source a before)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) : SourceSame a before.state.mem c.state.mem :=
  source_same_of_immutable (template_relation_source source rel) rel.2.1.immutable

theorem tokenPrefix_tail_preserved (tokens : Tokens a before) (prefixTokens : TokenPrefix a before committed)
    (tail : TemplateTail a committed scratch slots)
    (byte : ByteEffect (TokenRange a scratch slots) before.state t.state) : TokenPrefix a t committed := by
  have hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := token_nowrap tokens
  have outside : ∀ j off, j < committed → off < 16 → ¬ TokenRange a scratch slots (a.tokens+BitVec.ofNat 64 (16*j+off)) := by
    intro j off hj hoff
    have he := add_toNat a.tokens (16*j+off) (by have hc := prefixTokens.1; omega)
    simp only [TokenRange,ByteRange,he]
    have hcommitted := tail.1
    omega
  refine ⟨prefixTokens.1,?_,?_⟩
  · intro off hoff
    exact byte.2.1 _ (prefixTokens.2.1 off hoff)
  · intro j hj
    have eq : readToken t.state.mem a.tokens j = readToken before.state.mem a.tokens j := by
      have one : ∀ off, off ≤ 12 → t.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 =
          before.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 := by
        intro off hoff
        apply readLE_congr
        intro k hk
        have he : a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off+BitVec.ofNat 64 k =
            a.tokens+BitVec.ofNat 64 (16*j+(off+k)) := by simp only [BitVec.ofNat_add,BitVec.add_assoc]
        rw [he]
        exact (byte.1 _ (outside j (off+k) hj (by omega))).1
      dsimp only [readToken]
      congr 1
      · simpa only [BitVec.add_zero] using one 0 (by omega)
      · exact one 4 (by omega)
      · exact one 8 (by omega)
      · exact one 12 (by omega)
    rw [eq]
    exact prefixTokens.2.2 j hj

#print axioms template_relation_local
#print axioms tokenPrefix_tail_preserved
end Validator.Showcase.FragmentV1.Lexer.Scanners
