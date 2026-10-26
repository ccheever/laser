import S4Shape.V2.RootMemory.Obstruction
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the pre-repair memory row is inconsistent with entry transport.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 400000

/-- Coverage supplies a real valid input; the existing entry transport and
pre-repair memory row cannot both hold, even on that empty input. -/
theorem entry_memory_inconsistent (entry : EntryTransport) (memory : LegacyRootMemoryAgrees) : False := by
  obtain ⟨a, m, _, _, _, contract, _, _⟩ :=
    variant_coverage.2 0 (Nat.zero_le _) [] rfl rfl
  obtain ⟨c, d, pre, _, _, memF, memV, ⟨pair⟩, pools⟩ := entry a m contract
  have caller : FragmentV1Machine.SameCaller lexerS3 a a c.state.mem d.state.mem :=
    ⟨rfl, rfl, rfl, rfl, rfl, rfl, by intros; rw [memF, memV]⟩
  have valid : InputContract shapeProgram a d.state.mem := by rw [memV]; exact contract
  exact root_memory_entry_obstruction a a c d pre pair caller valid pools memory

#print axioms entry_memory_inconsistent
end S4Shape.V2.RootMemory
