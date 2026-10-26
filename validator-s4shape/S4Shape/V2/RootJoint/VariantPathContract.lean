import S4Shape.V2.RootJoint.PreparedCalls

-- @ref LLP 0002.003#118-s4-the-route — checked variant root prefixes use their actual steps, safety and caller effects.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def VariantPath (a : EntryInput) (fn : Function) (allowed : Addr → Prop)
    (mutable : List Name) (c t : Config) : Prop :=
  ∃ count, Steps shapeProgram count c t ∧ AccessSafe shapeProgram a count c ∧
    ImmutablePreserved shapeProgram a c.state.mem t.state.mem ∧
    Effect fn c t allowed mutable

noncomputable def VariantPath.count (h : VariantPath a fn allowed mutable c t) : Nat := h.choose
theorem VariantPath.steps (h : VariantPath a fn allowed mutable c t) :
    Steps shapeProgram h.count c t := h.choose_spec.1
theorem VariantPath.safe (h : VariantPath a fn allowed mutable c t) :
    AccessSafe shapeProgram a h.count c := h.choose_spec.2.1
theorem VariantPath.immutable (h : VariantPath a fn allowed mutable c t) :
    ImmutablePreserved shapeProgram a c.state.mem t.state.mem := h.choose_spec.2.2.1
theorem VariantPath.effect (h : VariantPath a fn allowed mutable c t) :
    Effect fn c t allowed mutable := h.choose_spec.2.2.2

theorem VariantPath.trans (h : VariantPath a fn allowed mutable c t)
    (k : VariantPath a fn allowed mutable t u) : VariantPath a fn allowed mutable c u := by
  obtain ⟨n,hp,hs,hm,he⟩ := h
  obtain ⟨m,kp,ks,km,ke⟩ := k
  exact ⟨n+m,hp.trans kp,access_safe_append hp hs ks,immutable_trans hm km,he.trans ke⟩


theorem VariantPath.refl (a : EntryInput) (live : LiveFrame fn c) :
    VariantPath a fn allowed mutable c c :=
  ⟨0,.refl _,trivial,CoreRules.immutable_refl _ _ _,Split.effect_refl live⟩

theorem VariantPath.todoStep (a : EntryInput) (live : LiveFrame fn c)
    (h : step shapeProgram c = .next { c with todo := todo }) :
    VariantPath a fn allowed mutable c { c with todo := todo } := by
  refine ⟨1,.single h,?_,CoreRules.immutable_refl _ _ _,?_⟩
  · simp only [AccessSafe,h]
    exact ⟨Or.inl rfl,trivial⟩
  · exact Split.effect_refl (c := c) live

#print axioms VariantPath.trans
end S4Shape.V2.RootJoint
