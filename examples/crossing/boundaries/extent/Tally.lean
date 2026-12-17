-- @ref LLP 0049.012.005#one-call-per-vector — the actual loop
-- calls the same four-word root at every iteration.
namespace Laser.Machine.Caller.Ibex

def rows (rs : List Row) := rs.flatMap store

theorem size_rows (rs : List Row) : (rows rs).length = 4 * rs.length := by
  induction rs with
  | nil => rfl
  | cons r rs ih =>
    change (store r ++ rows rs).length = _
    rw [List.length_append, ih]
    simp [store]; omega

private abbrev run := applyBlock machine

private theorem step_ok (r : Row) (f : Nat) :
    Live.fn1_0 run f (store r) = some (if empty r then (1 : Word) else 0) := by
  have h := Fixed.M_read.F_cleared.N4.total (store r) rfl f
  have value : result (store r) rfl =
      (if r.a = 0 ∧ r.b = 0 ∧ r.c = 0 ∧ r.d = 0 then 1 else 0) :=
    Option.some.inj (h.symm.trans (exactly_empty r.a r.b r.c r.d f))
  rw [show Live.fn1_0 run = Live.entry0 (applyBlock machine) from rfl,
      h, show Fixed.M_read.F_cleared.N4.result = result from rfl, value]
  simp [empty, BitVec.or_eq_zero_iff, and_assoc]

private theorem tally_loop (xs : List Word) (small : xs.length < 2^32)
    (f fuel i : Nat) (a : Word) (rest : List Row)
    (suffixEq : xs.drop i = rows rest)
    (size : i + 4 * rest.length = xs.length) (enough : rest.length < fuel) :
    iterate (Live.fn1_1_turn0 run f xs xs.length) fuel (a,i) =
      some (a + BitVec.ofNat 64 (rest.filter empty).length, xs.length) := by
  induction rest generalizing fuel i a with
  | nil =>
    simp at size
    subst i
    cases fuel with
    | zero => omega
    | succ n => simp [iterate, Live.fn1_1_turn0, minus]
  | cons r rest ih =>
    cases fuel with
    | zero => omega
    | succ n =>
      simp only [List.length_cons] at size enough
      have le : i ≤ xs.length := by omega
      have pos : xs.length - i ≥ 4 := by omega
      have drop : xs.drop (i+4) = rows rest := by rw [← List.drop_drop, suffixEq]; rfl
      have head : (rows (r :: rest)).take 4 = store r := by rfl
      have go := ih n (i+4) (a + (if empty r then 1#64 else 0#64)) drop (by omega) (by omega)
      rw [iterate]
      simp [Live.fn1_1_turn0, minus, le, pos, requireTrue, plus, show i+4 < 2^32 by omega,
        suffix, first, suffixEq, size_rows, show 4 ≤ 4 * (rest.length + 1) by omega, head, step_ok, go]
      cases h : empty r <;> simp [h, BitVec.ofNat_add]
      rw [BitVec.add_assoc, BitVec.add_comm (1#64)]

theorem tally (rs : List Row) (small : 4 * rs.length < 2^32)
    (f : Nat) (enough : rs.length < f) :
    (Current.M_read.F_tally f (rows rs)).map BitVec.toNat =
      some (rs.filter empty).length := by
  have safe : (rows rs).length < 2^32 := by rw [size_rows]; exact small
  have aligned : (rows rs).length % 4 = 0 := by rw [size_rows]; omega
  have loop := tally_loop (rows rs) safe f f 0 (0#64) rs (by simp) (by simp [size_rows]) enough
  have bound : (rs.filter empty).length < 2^64 := by
    have := List.length_filter_le empty rs
    omega
  change (Live.fn1_1 run f (rows rs)).map BitVec.toNat = _
  simp [Live.fn1_1, requireTrue, modulo, safe, aligned, loop, Nat.mod_eq_of_lt bound]

-- The same modeled caller running the portable packet has the
-- same result. Clang's choice of vector code is still trusted.
theorem portable_tally (rs : List Row) (small : 4 * rs.length < 2^32)
    (f : Nat) (enough : rs.length < f) :
    (Live.entry1 (applyBlock portable) f (rows rs)).map BitVec.toNat =
      some (rs.filter empty).length := by
  rw [← Live.entry1_equivalent]
  exact tally rs small f enough

#print axioms portable_tally
#print axioms tally
end Laser.Machine.Caller.Ibex
