
namespace Laser.Machine.Caller.Ibex

theorem scheduled_tally (rs : List Row) (small : 4 * rs.length < 2^32)
    (f : Nat) (enough : rs.length < f) :
    (Live.scheduled (applyBlock machine) f (rows rs)).map BitVec.toNat =
      some (rs.filter empty).length := by
  rw [Live.schedule_portable]
  exact portable_tally rs small f enough

theorem scheduled_reference :
    Live.scheduled (applyBlock machine) = entry1 (applyBlock machine) := by
  exact Current.M_read.F_tally.scheduled_agrees

-- A successful result alone could hide a missing test of the exit
-- guard. Check the entire complementary range of logical budgets.
private theorem short_loop (xs : List Word) (small : xs.length < 2^32)
    (f fuel i : Nat) (a : Word) (rest : List Row)
    (suffixEq : xs.drop i = rows rest)
    (size : i + 4 * rest.length = xs.length) (short : fuel ≤ rest.length) :
    iterate (Live.fn1_1_turn0 run f xs xs.length) fuel (a,i) = none := by
  induction fuel generalizing i a rest with
  | zero => rfl
  | succ n ih =>
    cases rest with
    | nil => simp at short
    | cons r rest =>
      simp only [List.length_cons] at size short
      have le : i ≤ xs.length := by omega
      have pos : xs.length - i ≥ 4 := by omega
      have drop : xs.drop (i+4) = rows rest := by rw [← List.drop_drop, suffixEq]; rfl
      have head : (rows (r :: rest)).take 4 = store r := by rfl
      have go := ih (i+4) (a + (if empty r then 1#64 else 0#64)) rest drop (by omega) (by omega)
      rw [iterate]
      simp [Live.fn1_1_turn0, minus, le, pos, requireTrue, plus, show i+4 < 2^32 by omega,
        suffix, first, suffixEq, size_rows, show 4 ≤ 4 * (rest.length + 1) by omega, head, step_ok, go]

theorem scheduled_short (rs : List Row) (small : 4 * rs.length < 2^32)
    (f : Nat) (short : f ≤ rs.length) :
    Live.scheduled (applyBlock machine) f (rows rs) = none := by
  have safe : (rows rs).length < 2^32 := by rw [size_rows]; exact small
  have aligned : (rows rs).length % 4 = 0 := by rw [size_rows]; omega
  have loop := short_loop (rows rs) safe f f 0 (0#64) rs (by simp) (by simp [size_rows]) short
  rw [Live.schedule_eq]
  change Live.fn1_1 run f (rows rs) = none
  simp [Live.fn1_1, requireTrue, modulo, safe, aligned, loop]

#print axioms scheduled_short
#print axioms scheduled_tally
#print axioms scheduled_reference

end Laser.Machine.Caller.Ibex
