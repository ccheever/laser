import SInline.RootPath

-- @ref LLP 0002.003#118-s4-the-route — checked variant root prefixes use their actual steps, safety and caller effects.
namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape.V2.RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def RootTrace (a : EntryInput) (fn : Function) (allowed : Addr → Prop)
    (mutable : List Name) (c t : Config) : Prop :=
  ∃ count, Steps inlineProgram count c t ∧ AccessSafe inlineProgram a count c ∧
    ImmutablePreserved inlineProgram a c.state.mem t.state.mem ∧
    Effect fn c t allowed mutable

noncomputable def RootTrace.count (h : RootTrace a fn allowed mutable c t) : Nat := h.choose
theorem RootTrace.steps (h : RootTrace a fn allowed mutable c t) :
    Steps inlineProgram h.count c t := h.choose_spec.1
theorem RootTrace.safe (h : RootTrace a fn allowed mutable c t) :
    AccessSafe inlineProgram a h.count c := h.choose_spec.2.1
theorem RootTrace.immutable (h : RootTrace a fn allowed mutable c t) :
    ImmutablePreserved inlineProgram a c.state.mem t.state.mem := h.choose_spec.2.2.1
theorem RootTrace.effect (h : RootTrace a fn allowed mutable c t) :
    Effect fn c t allowed mutable := h.choose_spec.2.2.2

theorem RootTrace.trans (h : RootTrace a fn allowed mutable c t)
    (k : RootTrace a fn allowed mutable t u) : RootTrace a fn allowed mutable c u := by
  obtain ⟨n,hp,hs,hm,he⟩ := h
  obtain ⟨m,kp,ks,km,ke⟩ := k
  exact ⟨n+m,hp.trans kp,access_safe_append hp hs ks,immutable_trans hm km,he.trans ke⟩


theorem RootTrace.refl (a : EntryInput) (live : LiveFrame fn c) :
    RootTrace a fn allowed mutable c c :=
  ⟨0,.refl _,trivial,CoreRules.immutable_refl _ _ _,Split.effect_refl live⟩

theorem RootTrace.todoStep (a : EntryInput) (live : LiveFrame fn c)
    (h : step inlineProgram c = .next { c with todo := todo }) :
    RootTrace a fn allowed mutable c { c with todo := todo } := by
  refine ⟨1,.single h,?_,CoreRules.immutable_refl _ _ _,?_⟩
  · simp only [AccessSafe,h]
    exact ⟨Or.inl rfl,trivial⟩
  · exact Split.effect_refl (c := c) live

#print axioms RootTrace.trans
end SInline
