import SInline.Operational
import S4Shape.V2.RootMemory.CellLockstep
import S4Shape.Callee.PrepScope

-- @ref LLP 0002.003#118-s4-the-route — retain live caller metadata on the same actual execution used by call substitution.
namespace SInline.Liveness
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.RootMemory.CellLockstep

 theorem entry_bounds (entry : S4Shape.EntryPair fn vn visible c d) : Bounds c ∧ Bounds d := by
  constructor
  · refine ⟨?_,entry.frozenReady.2.2.2.2.2.2.2.2.1⟩
    intro frame member binding included
    simp only [List.mem_cons,List.mem_map] at member
    rcases member with rfl | ⟨caller,called,rfl⟩
    · exact (entry.frozenReady.2.2.2.2.1 binding included).1
    · exact (entry.cells.bounds binding.cell (entry.cells.callers caller called binding included)).1
  · refine ⟨?_,entry.variantReady.2.2.2.2.2.2.2.2.1⟩
    intro frame member binding included
    simp only [List.mem_cons,List.mem_map] at member
    rcases member with rfl | ⟨caller,called,rfl⟩
    · exact (entry.variantReady.2.2.2.2.1 binding included).1
    · exact entry.variantCallerBounds caller called binding included

 theorem after_steps (live : LiveFrame fn c) (bounds : Bounds c) (path : Steps p count c t)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers) : LiveFrame fn t ∧ Bounds t := by
  have afterBounds := bounds_steps path bounds
  exact ⟨live.after frame callers (S4Shape.Callee.steps_nextCell_mono path) afterBounds.2,afterBounds⟩

 theorem after_checked (live : LiveFrame fn c) (bounds : Bounds c)
    (checked : Checked p a statement c exit_ values t) (frame : t.frame = c.frame) :
    LiveFrame fn t ∧ Bounds t := by
  have afterBounds := bounds_steps checked.segment.path bounds
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have grows : c.state.nextCell ≤ t.state.nextCell := S4Shape.Callee.steps_nextCell_mono (c := {c with todo := .stmt statement::c.todo}) checked.segment.path
  exact ⟨live.after frame callers grows afterBounds.2,afterBounds⟩

#print axioms entry_bounds
#print axioms after_checked
end SInline.Liveness
