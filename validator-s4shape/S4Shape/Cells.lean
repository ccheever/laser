import S4Shape.Local
import Validator.Showcase.FragmentV1Rules.Locals

-- @ref LLP 0002.003#118-s4-the-route — exact caller-cell equality follows from formal aliases and frame separation.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem inout_param (name : Name) (h : name ∈ inoutNames fn) :
    name ∈ fn.params.flatMap paramNames := by
  obtain ⟨p, hp, hn⟩ := List.mem_flatMap.mp h
  cases p with
  | value n => simp at hn
  | buffer b => simp at hn
  | inout ns => exact List.mem_flatMap.mpr ⟨.inout ns, hp, hn⟩

theorem mapped_binding (entries : EntryPair fn vn visible c d)
    (h : name ∈ inoutNames fn) :
    ∃ b e, c.frame.binding name = .ok b ∧ d.frame.binding name = .ok e ∧
      entries.cells.owns b.cell ∧ entries.cells.rename b.cell = e.cell := by
  obtain ⟨p, hp, hn⟩ := List.mem_flatMap.mp h
  cases p with
  | value n => simp at hn
  | buffer b => simp at hn
  | inout ns =>
    obtain ⟨b, e, hb, he, own, _, mapped, _⟩ := entries.cells.inouts ns hp name hn
    exact ⟨b, e, hb, he, own, mapped⟩

private theorem cells_of_reads {f g : Frame} {sF sV : State} {b e : Binding} {name : Name} (hb : f.binding name = .ok b) (he : g.binding name = .ok e)
    (reads : f.read sF name = g.read sV name) : sF.cells b.cell = sV.cells e.cell := by
  simp only [Frame.read, hb, he, Bind.bind, Except.bind] at reads
  cases hs : sF.cells b.cell <;> cases ht : sV.cells e.cell <;>
    simp_all [Option.toExcept]

/-- Current private locals are excluded from the public map by EntryPair's
freshness/separation clauses. Caller and borrowed cells retain exact values. -/
theorem caller_cells_equal (entries : EntryPair fn vn visible c d)
    {writes : Addr → Prop} {mutable : List Name}
    (effectF : Effect fn c t writes mutable) (effectV : Effect vn d u writes mutable)
    (formals : ∀ name ∈ fn.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name) :
    ∀ cell, entries.cells.owns cell →
      t.state.cells cell = u.state.cells (entries.cells.rename cell) := by
  rcases effectF with ⟨frameF, _, _, _, _, _, cellsF, _, _⟩
  rcases effectV with ⟨frameV, _, _, _, _, _, cellsV, _, _⟩
  intro cell owned
  by_cases bound : ∃ b ∈ c.frame.bindings, b.cell = cell
  · obtain ⟨b, member, rfl⟩ := bound
    have hn := entries.cells.frozenSeparation b member owned
    obtain ⟨bf, bv, bindF, bindV, _, mapped⟩ := mapped_binding entries hn
    have same : bf = b := Except.ok.inj (bindF.symm.trans (entries.frozenBindings b member))
    subst bf
    rw [mapped]
    apply cells_of_reads (f := t.frame) (g := u.frame) (name := b.decl.name)
    · simpa only [frameF] using bindF
    · simpa only [frameV] using bindV
    · exact formals _ (inout_param _ hn)
  · have outsideF : ∀ b ∈ c.frame.bindings, b.cell ≠ cell := by
      intro b member eq
      exact bound ⟨b, member, eq⟩
    have outsideV : ∀ b ∈ d.frame.bindings, b.cell ≠ entries.cells.rename cell := by
      intro b member eq
      have hn := entries.cells.variantSeparation b member cell owned eq.symm
      obtain ⟨bf, bv, bindF, bindV, ownF, mapped⟩ := mapped_binding entries hn
      have same : bv = b := Except.ok.inj (bindV.symm.trans (entries.variantBindings b member))
      subst bv
      have sameCell : bf.cell = cell := entries.cells.injective _ _ ownF owned (mapped.trans eq)
      exact bound ⟨bf, binding_member bindF, sameCell⟩
    exact (cellsF cell (entries.cells.bounds cell owned).1 outsideF).trans
      ((entries.cells.values cell owned).trans
        (cellsV _ (entries.cells.bounds cell owned).2 outsideV).symm)

#print axioms caller_cells_equal
end S4Shape
