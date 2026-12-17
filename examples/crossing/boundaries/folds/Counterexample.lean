-- For the one-line mutant only. Its substitution theorem still
-- holds. Its result disagrees with the independent cardinality.
namespace Laser.Machine.Caller

private def row : List Word := [0,0,0,1,0,0,0,0]

set_option maxRecDepth 8192 in
set_option maxHeartbeats 2000000 in
theorem wrong_field :
    entry0 (applyBlock machine) 9 row = some 0 ∧
    (row.map (ones 64)).sum = 1 := by
  rw [entry0_equivalent]
  exact ⟨rfl,rfl⟩

#print axioms wrong_field
end Laser.Machine.Caller
