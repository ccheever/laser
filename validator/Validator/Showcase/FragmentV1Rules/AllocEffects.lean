import Validator.Showcase.FragmentV1Rules.SummaryCalls
import Validator.Showcase.FragmentV1Rules.StoreMemory

/-!
[inferred] Local-cell allocation and bounded scratch writes compose independently.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — effect footprints across allocating calls and stores.
-/
namespace Validator.Showcase.FragmentV1.Hoare

structure AllocEffect (p : Program) (a : EntryInput) (readonly : List Name) (writes : Addr → Prop)
    (f : Frame) (s t : State) : Prop where
  grows : s.nextCell ≤ t.nextCell
  outside : ∀ cell, cell < s.nextCell → (∀ b ∈ f.bindings, b.cell ≠ cell) → t.cells cell = s.cells cell
  params : ∀ name ∈ readonly, f.read t name = f.read s name
  fresh : (∀ b ∈ f.bindings, b.cell < s.nextCell) →
    (∀ cell, s.nextCell ≤ cell → s.cells cell = none) → ∀ cell, t.nextCell ≤ cell → t.cells cell = none
  bytes : ByteEffect writes s t
  immutable : ImmutablePreserved p a s.mem t.mem

namespace AllocEffect

theorem localUpdate (h : LocalEffect f readonly s t) : AllocEffect p a readonly writes f s t := by
  have read := AllocReadEffect.localUpdate h
  refine ⟨read.grows,read.outside,read.params,read.fresh,?_,?_⟩
  · refine ⟨(fun x _ => ⟨congrFun read.memory x,congrFun read.initialized x⟩),
      (fun x hx => by simpa only [read.initialized] using hx),?_⟩
    obtain ⟨delta,hd,hr⟩ := read.reads
    refine ⟨delta,hd,?_⟩
    intro e he hw j hj
    have := hr e he hw
    omega
  · rw [h.2.1]
    exact immutable_refl _ _ _

theorem of_read (h : AllocReadEffect readonly f s t) : AllocEffect p a readonly writes f s t := by
  refine ⟨h.grows,h.outside,h.params,h.fresh,?_,?_⟩
  · refine ⟨(fun x _ => ⟨congrFun h.memory x,congrFun h.initialized x⟩),
      (fun x hx => by simpa only [h.initialized] using hx),?_⟩
    obtain ⟨delta,hd,hr⟩ := h.reads
    refine ⟨delta,hd,?_⟩
    intro e he hw j hj
    have := hr e he hw
    omega
  · rw [h.memory]
    exact immutable_refl _ _ _

theorem trans (h : AllocEffect p a readonly writes f s t) (k : AllocEffect p a readonly writes f t u) :
    AllocEffect p a readonly writes f s u := by
  refine ⟨Nat.le_trans h.grows k.grows,?_,?_,?_,h.bytes.trans k.bytes,immutable_trans h.immutable k.immutable⟩
  · intro cell hc ho
    exact (k.outside cell (Nat.lt_of_lt_of_le hc h.grows) ho).trans (h.outside cell hc ho)
  · intro name hn
    exact (k.params name hn).trans (h.params name hn)
  · intro bounds fresh
    exact k.fresh (fun b hb => Nat.lt_of_lt_of_le (bounds b hb) h.grows) (h.fresh bounds fresh)

end AllocEffect

theorem allocEffectSystem (p : Program) (a : EntryInput) (readonly : List Name) (writes : Addr → Prop) :
    Symbolic.EffectSystem readonly (AllocEffect p a readonly writes) :=
  ⟨AllocEffect.localUpdate,AllocEffect.trans⟩

#print axioms AllocEffect.trans
end Validator.Showcase.FragmentV1.Hoare
