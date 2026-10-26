import S4Shape.V2.RootMemory.Obstruction
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check nonvacuity of the current conditional assembly's row interface.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 400000

/-- Coverage supplies a real valid input; the existing entry transport and
memory row cannot both hold, even on that empty input. -/
theorem entry_memory_inconsistent (entry : EntryTransport) (memory : RootMemoryAgrees) : False := by
  obtain ⟨a, m, _, _, _, contract, _, _⟩ :=
    variant_coverage.2 0 (Nat.zero_le _) [] rfl rfl
  obtain ⟨c, d, pre, _, _, memF, memV, ⟨pair⟩, pools⟩ := entry a m contract
  have caller : FragmentV1Machine.SameCaller lexerS3 a a c.state.mem d.state.mem :=
    ⟨rfl, rfl, rfl, rfl, rfl, rfl, by intros; rw [memF, memV]⟩
  have valid : InputContract shapeProgram a d.state.mem := by rw [memV]; exact contract
  exact root_memory_entry_obstruction a a c d pre pair caller valid pools memory

/-- This is a defect in the current split, not an admission or a failure of the
intended canonical refinement. Pinning V2's root task repairs the quantifier. -/
theorem assembly_rows_inconsistent (static : StaticRows) (semantic : SemanticRows) : False :=
  entry_memory_inconsistent static.entry
    (semantic.rootMemory emit_refines (scan_refines_of_rows semantic))

#print axioms entry_memory_inconsistent
#print axioms assembly_rows_inconsistent
end S4Shape.V2.RootMemory
