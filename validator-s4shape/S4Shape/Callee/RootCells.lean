import S4Shape.Callee.Local

/-!
[observed] CellMap uses one function for scalar-cell numbers and record-root
numbers. Consequently a formal borrow must preserve root/cell coincidences.
This requirement is not supplied for private locals by a parent EntryPair.
The results below isolate the requirement without weakening FunctionRefines.
-- @ref LLP 0002.003#118-s4-the-route — make the nested inout-entry bridge explicit in unchanged-caller replay.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem inout_cell_root_coincidence (entries : EntryPair fn vn visible c d)
    (borrow : Param.inout names ∈ fn.params) (member : name ∈ names)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e) :
    (b.cell = b.root ↔ e.cell = e.root) := by
  obtain ⟨bf,bv,foundF,foundV,ownsCell,ownsRoot,mappedCell,mappedRoot⟩ :=
    entries.cells.inouts names borrow name member
  have sameF : bf = b := Except.ok.inj (foundF.symm.trans source)
  have sameV : bv = e := Except.ok.inj (foundV.symm.trans target)
  subst bf
  subst bv
  constructor
  · intro same
    exact mappedCell.symm.trans ((congrArg entries.cells.rename same).trans mappedRoot)
  · intro same
    exact entries.cells.injective b.cell b.root ownsCell ownsRoot
      (mappedCell.trans (same.trans mappedRoot.symm))

theorem no_entryPair_of_inout_cell_root_mismatch
    (borrow : Param.inout names ∈ fn.params) (member : name ∈ names)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (coincides : b.cell = b.root) (separate : e.cell ≠ e.root) :
    ¬ Nonempty (EntryPair fn vn visible c d) := by
  rintro ⟨entries⟩
  exact separate ((inout_cell_root_coincidence entries borrow member source target).mp coincides)

#print axioms inout_cell_root_coincidence
#print axioms no_entryPair_of_inout_cell_root_mismatch
end S4Shape.Callee
