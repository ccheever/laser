import S4Shape.V2.RootMemory.Cells
import Init.Data.List.Perm

-- @ref LLP 0002.003#118-s4-the-route — check the existing helper-entry relation before using it under the smaller literal root frame.
namespace S4Shape.V2.RootMemory.CallCellMap
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 1000000
set_option maxRecDepth 16384

/-- CellMap.callers owns every suspended frozen caller cell. Its injective
renaming and target bounds therefore impose this cardinality condition. -/
theorem caller_length_le (entries : EntryPair fn vn visible c d) (caller : Caller)
    (member : caller ∈ c.callers) (distinct : (caller.frame.bindings.map (·.cell)).Nodup) :
    caller.frame.bindings.length ≤ d.state.nextCell := by
  let mapped := caller.frame.bindings.map (fun b => entries.cells.rename b.cell)
  have unique : mapped.Nodup := by
    apply List.pairwise_map.mpr
    apply List.Pairwise.imp_of_mem (p := List.pairwise_map.mp distinct)
    intro b e hb he different equal
    exact different (entries.cells.injective b.cell e.cell
      (entries.cells.callers caller member b hb) (entries.cells.callers caller member e he) equal)
  have subset : mapped ⊆ List.range d.state.nextCell := by
    intro cell member
    obtain ⟨b,binding,rfl⟩ := List.mem_map.mp member
    exact List.mem_range.mpr (entries.cells.bounds b.cell (entries.cells.callers caller ‹caller ∈ c.callers› b binding)).2
  have bound := unique.length_le_of_subset subset
  simpa only [mapped,List.length_map,List.length_range] using bound

theorem root_frame_obstruction (caller : Caller) (member : caller ∈ c.callers)
    (shape : caller.frame.bindings.map (·.decl) = LaserFragment.fn_935.locals)
    (distinct : (caller.frame.bindings.map (·.cell)).Nodup) (small : d.state.nextCell < 375) :
    ¬ Nonempty (EntryPair fn vn visible c d) := by
  rintro ⟨entries⟩
  have length : caller.frame.bindings.length = 375 := by
    have equality := congrArg List.length shape
    simpa only [List.length_map,show LaserFragment.fn_935.locals.length = 375 from rfl] using equality
  have bound := caller_length_le entries caller member distinct
  omega

theorem literal_frame_counts : shapeRoot.locals.length = 80 ∧ shapeEmit.locals.length = 12 := ⟨rfl,rfl⟩

/-- This is an obstruction to a particular call adapter, not to the root
memory row or canonical refinement. Direct helper run theorems can avoid it. -/
theorem first_emit_frame_obstruction (caller : Caller) (member : caller ∈ c.callers)
    (shape : caller.frame.bindings.map (·.decl) = LaserFragment.fn_935.locals)
    (distinct : (caller.frame.bindings.map (·.cell)).Nodup)
    (counter : d.state.nextCell = shapeRoot.locals.length+shapeEmit.locals.length) :
    ¬ Nonempty (EntryPair LaserFragment.fn_933 shapeEmit visible c d) := by
  apply root_frame_obstruction caller member shape distinct
  rw [counter,literal_frame_counts.1,literal_frame_counts.2]
  decide

#print axioms caller_length_le
#print axioms first_emit_frame_obstruction
end S4Shape.V2.RootMemory.CallCellMap
