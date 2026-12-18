import Bounds

namespace Laser.Machine.Caller.Pixels
def paired (x : Word) := pairSum 1 (bytePop x)
def push (w a b : Word) := fieldAdd 2 (fieldAdd 2 w (paired a)) (paired b)

theorem pairCount (x : Word) : fits 2 (paired x) 16 ∧ amount 2 (paired x) = ones 64 x := by
  rw [← (pop x).2]
  exact bins _ 8 (pop x).1 (by decide)

theorem adds (w a b : Word) (k : Nat) (start : fits 2 w k) (safe : k + 32 < 65536) :
    fits 2 (push w a b) (k + 32) ∧
    amount 2 (push w a b) = amount 2 w + ones 64 a + ones 64 b := by
  have each : ∀ p ∈ [paired a, paired b], fits 2 p 16 := by
    simp only [List.mem_cons, List.not_mem_nil, or_false]
    rintro p (rfl|rfl)
    · exact (pairCount a).1
    · exact (pairCount b).1
  have h := batch 2 (by decide) _ 16 each w k start safe
  rw [show [paired a, paired b].length * 16 = 32 by rfl] at h
  simpa only [List.foldl_cons, List.foldl_nil, List.map_cons, List.map_nil,
    List.sum_cons, List.sum_nil, Nat.add_zero, (pairCount a).2, (pairCount b).2,
    Nat.add_assoc, push] using h

end Laser.Machine.Caller.Pixels
