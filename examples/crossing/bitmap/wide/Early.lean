import Bounds

namespace Laser.Machine.Caller.Pixels
def push (w a b : Word) := fieldAdd 2 w (pairSum 1 (byteAdd (bytePop a) (bytePop b)))

theorem adds (w a b : Word) (k : Nat) (start : fits 2 w k) (safe : k + 32 < 65536) :
    fits 2 (push w a b) (k + 32) ∧
    amount 2 (push w a b) = amount 2 w + ones 64 a + ones 64 b := by
  obtain ⟨both, total⟩ := combine _ _ 8 8 (pop a).1 (pop b).1 (by decide)
  obtain ⟨ok, eq⟩ := bins _ 16 both (by decide)
  obtain ⟨bound, sum⟩ := merge 2 (by decide) _ _ k 32 start ok safe
  refine ⟨bound, ?_⟩
  unfold push
  rw [sum, eq, total, (pop a).2, (pop b).2, Nat.add_assoc]

end Laser.Machine.Caller.Pixels
