import Validator.Showcase.LexerLeaf.Scanners.Common
import Validator.Showcase.LexerLeaf.Simple.TokenPrefix
import Validator.Showcase.FragmentV1Rules.AllocEffects
import Validator.Showcase.FragmentV1Rules.ImmutableInput

/-!
[inferred] Scratch writes preserve the input contract, live caller cells and committed tokens.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — template tail framing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c t : Config}

theorem byteEffect_of_effect (h : Effect fn c t writes mutable) : ByteEffect writes c.state t.state :=
  ⟨h.2.2.2.2.1,h.2.2.2.2.2.1,h.2.2.2.2.2.2.2.2⟩

theorem context_of_effect (context : Context a c) (frame : t.frame = c.frame)
    (h : AllocEffect lexerS3 a readonly writes c.frame c.state t.state) : Context a t := by
  refine ⟨inputContract_of_immutable (by decide) context.1 h.immutable,?_,?_,?_⟩
  · simpa only [frame] using context.2.1
  · simpa only [frame] using context.2.2.1
  · intro addr ha
    exact h.bytes.2.1 addr (context.2.2.2 addr ha)

theorem source_of_effect (source : Source a c) (frame : t.frame = c.frame)
    (h : AllocEffect lexerS3 a readonly writes c.frame c.state t.state) : Source a t :=
  ⟨context_of_effect source.1 frame h,by simpa only [frame] using source.2⟩

theorem tokens_of_effect (tokens : Tokens a c) (frame : t.frame = c.frame)
    (h : AllocEffect lexerS3 a readonly writes c.frame c.state t.state) : Tokens a t :=
  ⟨context_of_effect tokens.1 frame h,by simpa only [frame] using tokens.2⟩

theorem live_of_effect (live : Live c) (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (h : AllocEffect lexerS3 a readonly writes c.frame c.state t.state) : Live t := by
  refine ⟨?_,h.fresh live.bounds live.fresh,?_,?_⟩
  · simpa only [frame] using (fun b hb => Nat.lt_of_lt_of_le (live.bounds b hb) h.grows)
  · simpa only [frame] using live.rank
  · simpa only [callers] using live.ranks

theorem effect_of_alloc (ready : FrameReady fn c) (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (h : AllocEffect lexerS3 a (fn.params.flatMap paramNames) writes c.frame c.state t.state) : Effect fn c t writes := by
  have bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell := fun b hb => (ready.2.2.2.2.1 b hb).1
  refine ⟨frame,callers,h.grows,h.fresh bounds ready.2.2.2.2.2.2.2.2.1,
    h.bytes.1,h.bytes.2.1,h.outside,?_,h.bytes.2.2⟩
  intro name hn _
  rw [frame]
  exact h.params name hn

theorem tokenRange_subset (lo : scratch ≤ index) (hi : index < scratch+slots) :
    ∀ addr, TokenRange a index 1 addr → TokenRange a scratch slots addr := by
  intro addr h
  simp only [TokenRange,ByteRange] at h ⊢
  constructor <;> omega

end Validator.Showcase.FragmentV1.Lexer.Scanners

namespace Validator.Showcase.FragmentV1.Hoare

theorem ByteEffect.weaken (h : ByteEffect small s t) (subset : ∀ addr, small addr → large addr) : ByteEffect large s t := by
  refine ⟨fun addr hnot => h.1 addr (fun hsmall => hnot (subset addr hsmall)),h.2.1,?_⟩
  obtain ⟨delta,hd,hw⟩ := h.2.2
  exact ⟨delta,hd,fun e he hew j hj => subset _ (hw e he hew j hj)⟩

theorem AllocEffect.weaken (h : AllocEffect p a readonly small f s t) (subset : ∀ addr, small addr → large addr) :
    AllocEffect p a readonly large f s t :=
  ⟨h.grows,h.outside,h.params,h.fresh,h.bytes.weaken subset,h.immutable⟩

end Validator.Showcase.FragmentV1.Hoare
