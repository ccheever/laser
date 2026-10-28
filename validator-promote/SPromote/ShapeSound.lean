import SPromote.SourceRows
import SPromote.PureSound

/-!
[inferred] The checked source shape supplies non-writeback, stable frame base,
reserved registers, and exclusion of LR from ordinary scalar data. These facts
are semantic premises rather than assumptions about the allocator's parser.
-- @ref LLP 0002.003#118-s4-the-route — derive full instruction framing from source shape certificates.
-/
namespace SPromote.ShapeSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem not_contains (names : List Nat) (location : Nat) (checked : (!names.contains location) = true) :
    location ∉ names := by
  intro member
  have contains : names.contains location = true := List.contains_iff_mem.mpr member
  rw [contains] at checked
  contradiction

structure Valid (row : Static.Row) (instruction : Arm64.Instr) : Prop where
  edges : SourceShape.edges row = true
  returns : SourceShape.returnShape row instruction = true
  addressing : SourceShape.scalarAddressing instruction = true
  frameUse : SourceShape.frameUse row instruction = true
  linkUse : SourceShape.linkUse row instruction = true
  noBase : 6 ∉ row.definitions
  noReserved18 : 18 ∉ row.definitions
  noReserved29 : row.call = false → 29 ∉ row.definitions

theorem valid (row : Static.Row) (instruction : Arm64.Instr)
    (checked : SourceShape.rowCheck row instruction = true) : Valid row instruction := by
  simp only [SourceShape.rowCheck,Bool.and_eq_true,and_assoc] at checked
  rcases checked with ⟨a,b,c,d,e,f,g,h⟩
  refine ⟨a,b,c,d,e,not_contains _ _ f,not_contains _ _ g,?_⟩
  intro notCall
  have noWrite : (!row.definitions.contains 29) = true := by simpa only [notCall,Bool.false_or] using h
  exact not_contains _ _ noWrite

theorem no_writeback (instruction : Arm64.Instr) (checked : SourceShape.scalarAddressing instruction = true) :
    SummarySound.NoWriteback instruction := by
  cases instruction with
  | memory load size rt rn address =>
    cases address with
    | pre offset => cases size <;> simp [SourceShape.scalarAddressing] at checked
    | post offset => cases size <;> simp [SourceShape.scalarAddressing] at checked
    | reg register extend amount => cases size <;> simp [SourceShape.scalarAddressing] at checked
    | offset offset => trivial
  | _ => trivial

theorem pure_links (row : Static.Row) (instruction : Arm64.Instr)
    (eligible : PureSound.supported instruction = true) (checked : SourceShape.linkUse row instruction = true) :
    30 ∉ row.uses ∧ 30 ∉ row.definitions := by
  have shape : SourceShape.linkUse row instruction = (!row.uses.contains 30 && !row.definitions.contains 30) := by
    have normalize (guard : Bool) : (if guard then true else false) = guard := by cases guard <;> rfl
    cases instruction <;> simp only [PureSound.supported] at eligible <;>
      first | contradiction | exact normalize (!row.uses.contains 30 && !row.definitions.contains 30)
  rw [shape] at checked
  simp only [Bool.and_eq_true] at checked
  exact ⟨not_contains _ _ checked.1,not_contains _ _ checked.2⟩

#print axioms no_writeback
#print axioms pure_links
end SPromote.ShapeSound
