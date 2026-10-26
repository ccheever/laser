import S4Shape.Cells
import S4Shape.V2.Local

-- @ref LLP 0002.003#118-s4-the-route — replay scalar writes through the retained caller/inout cell renaming.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- A retained name either denotes the corresponding borrowed cell on both
sides, or denotes private cells outside the caller map on both sides. -/
theorem assignment_aliases (entries : EntryPair fn vn visible c d)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (cell : Nat) (owned : entries.cells.owns cell) :
    cell = b.cell ↔ entries.cells.rename cell = e.cell := by
  by_cases borrowed : name ∈ inoutNames fn
  · obtain ⟨bf,bv,bfBinding,bvBinding,ownBinding,mapped⟩ := mapped_binding entries borrowed
    have eqF : bf = b := Except.ok.inj (bfBinding.symm.trans source)
    have eqV : bv = e := Except.ok.inj (bvBinding.symm.trans target)
    subst bf
    subst bv
    constructor
    · intro same; subst cell; exact mapped
    · intro same
      exact entries.cells.injective cell b.cell owned ownBinding (same.trans mapped.symm)
  · have sourceName := Hoare.binding_name source
    have targetName := Hoare.binding_name target
    constructor
    · intro same
      have ownBinding : entries.cells.owns b.cell := same ▸ owned
      have inout := entries.cells.frozenSeparation b (Hoare.binding_member source) ownBinding
      exact False.elim (borrowed (sourceName ▸ inout))
    · intro same
      have inout := entries.cells.variantSeparation e (Hoare.binding_member target) cell owned same
      exact False.elim (borrowed (targetName ▸ inout))

/-- Equal computed values preserve every mapped cell, including forwarded
borrows and untouched caller cells. The current states may already contain
arbitrary earlier scalar updates. -/
theorem paired_assignment_cells {s t : State} (entries : EntryPair fn vn visible c d)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (equal : ∀ cell, entries.cells.owns cell → s.cells cell = t.cells (entries.cells.rename cell))
    (value : Value) :
    ∀ cell, entries.cells.owns cell →
      (s.setCell b.cell value).cells cell =
        (t.setCell e.cell value).cells (entries.cells.rename cell) := by
  intro cell owned
  have aliases := assignment_aliases entries source target cell owned
  by_cases same : cell = b.cell
  · have sameV : entries.cells.rename b.cell = e.cell := same ▸ aliases.mp same
    simp only [State.setCell,same,sameV,ite_true]
  · have other : entries.cells.rename cell ≠ e.cell := fun eq => same (aliases.mpr eq)
    simpa only [State.setCell,same,other,ite_false] using equal cell owned

/-- Erasing a private assignment preserves the caller map without a matching
write. The hypothesis is about inout ownership, not a temporary's spelling. -/
theorem erased_assignment_cells {s t : State} (entries : EntryPair fn vn visible c d)
    (source : c.frame.binding name = .ok b) (privateCell : name ∉ inoutNames fn)
    (equal : ∀ cell, entries.cells.owns cell → s.cells cell = t.cells (entries.cells.rename cell))
    (value : Value) :
    ∀ cell, entries.cells.owns cell →
      (s.setCell b.cell value).cells cell = t.cells (entries.cells.rename cell) := by
  intro cell owned
  have other : cell ≠ b.cell := by
    intro same
    have ownBinding : entries.cells.owns b.cell := same ▸ owned
    have inout := entries.cells.frozenSeparation b (Hoare.binding_member source) ownBinding
    exact privateCell ((Hoare.binding_name source) ▸ inout)
  simpa only [State.setCell,other,ite_false] using equal cell owned

#print axioms assignment_aliases
#print axioms paired_assignment_cells
#print axioms erased_assignment_cells
end S4Shape.V2.ScanValues
