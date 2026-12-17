-- @ref LLP 0049.012.004#revision — each actual RegSet contains four words.
namespace Laser.Machine.Caller

private theorem combined (a b c d : Word) (f : Nat) :
    fn0_2 (applyBlock portable) f [a,b,c,d] =
      some ((a ||| b) ||| (c ||| d)) := by rfl

theorem exactly_empty (a b c d : Word) (f : Nat) :
    Current.M_read.F_cleared f [a,b,c,d] =
      some (if a = 0 ∧ b = 0 ∧ c = 0 ∧ d = 0 then 1 else 0) := by
  rw [Current.M_read.F_cleared.agrees]
  unfold Reference.M_read.F_cleared
  rw [entry0_equivalent]
  simp [entry0, fn1_2, fn0_3, requireTrue, combined, BitVec.or_eq_zero_iff, and_assoc]
  split <;> rfl

#print axioms exactly_empty
end Laser.Machine.Caller
