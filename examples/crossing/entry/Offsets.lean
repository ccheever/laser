-- @ref LLP 0050.001.008#one-contract-across-store-schedules
import CarryValues
namespace ArmBlock.Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- Register names and byte displacements are supplied by the author.
-- The old and new live cursors need not have the same bit pattern.
def offsets (i j : Nat) (regs vecs : List (Nat × Nat)) (narrow : List Nat)
    (cursors : List (Nat × Nat × Nat)) : Cuts where
  meets := (loop i j regs vecs narrow).meets
  holds := fun p s q t =>
    (loop i j regs vecs narrow).holds p s q t ∧
    ∀ z ∈ cursors, X (s.r z.1) = X (t.r z.2.1 + z.2.2)

macro "carry_offsets " data:term:max " within " fuel:num : tactic => `(tactic| (
  refine ⟨$data,?_,?_⟩
  · intro i s j t meet h
    simp [offsets,loop] at meet
    obtain ⟨rfl,rfl⟩ := meet
    simp [offsets,loop] at h
    refine ⟨$fuel,?_⟩
    unfold offsets
    value_path <;> (repeat' first | apply And.intro | intro) <;> (unfold X at *; omega)
  · intro s
    refine ⟨$fuel,?_⟩
    unfold offsets
    value_path <;> (repeat' first | apply And.intro | intro) <;> (unfold X at *; omega)))

end ArmBlock.Values
