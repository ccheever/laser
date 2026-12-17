
namespace Laser.Machine.Caller.Fold

-- Count low bits by shifting one bit at a time, independently of the
-- lane schedule used in the image.
private theorem pop_row (a b c d : Word) :
    raw a b c d = BitVec.ofNat 64 (ones 64 a + ones 64 b + ones 64 c + ones 64 d) := by
  let input := fun i : Nat => [a,b,c,d][i]?.getD (0#64)
  change horizontal input 16 (.add (.count (.word 0)) (.count (.word 2)))
    (.add (.count (.word 1)) (.count (.word 3))) = _
  rw [horizontal16, sum_add_exact _ _ _ _ (by decide), sum_add_exact _ _ _ _ (by decide)]
  simp only [sum_exact, input, show 8*8 = 64 from rfl]
  exact congrArg (BitVec.ofNat 64) (show
    ones 64 a + ones 64 c + (ones 64 b + ones 64 d) =
    ones 64 a + ones 64 b + ones 64 c + ones 64 d from by omega)

private theorem total (xs : List Word) (aligned : xs.length % 4 = 0) :
    sum xs = BitVec.ofNat 64 (xs.map (ones 64)).sum := by
  match xs with
  | [] => rfl
  | [a] | [a,_] | [a,_,_] => simp at aligned
  | a::b::c::d::rest =>
    simp only [List.length_cons] at aligned
    have tail := total rest (by omega)
    simp only [sum, observe, mode, Bool.false_eq_true, ↓reduceIte, pop_row, tail,
      List.map_cons, List.sum_cons, BitVec.ofNat_add, BitVec.add_assoc]

theorem checked_count (xs : List Word) (small : xs.length < 2^32)
    (aligned : xs.length % 4 = 0) (fuel : Nat) (enough : xs.length / 4 < fuel) :
    Image.Checked image ∧
    (scheduled (applyBlock machine) fuel xs).map BitVec.toNat =
      some (xs.map (ones 64)).sum := by
  have bound : (xs.map (ones 64)).sum ≤ xs.length * 64 := by
    clear aligned small enough
    induction xs with
    | nil => simp
    | cons a xs ih =>
      rw [List.map_cons, List.sum_cons, List.length_cons, Nat.succ_mul]
      have := ones_le 64 a
      omega
  have fits : (xs.map (ones 64)).sum < 2^64 := by omega
  refine ⟨checked, ?_⟩
  rw [folded xs small aligned fuel enough, total xs aligned]
  simp [Nat.mod_eq_of_lt fits]

#print axioms checked_count

end Laser.Machine.Caller.Fold
