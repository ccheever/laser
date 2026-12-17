-- @ref LLP 0049.012.009#revision — quantify the affine checks over
-- every possible cursor, including points strictly between the vertices.
namespace Fold.Image

def Linear.eval (x : Linear) (p r : Int) := x.r*r + x.k + x.p*p

def Range.covers (q : Range) (p r : Int) : Prop :=
  q.lo ≤ r ∧ r ≤ q.hi ∧ 0 ≤ p ∧ p + r ≤ limit ∧ (q.start = true → p = 0)

private theorem between (a k l r h : Int) (left : l ≤ r) (right : r ≤ h) :
    min (a*l + k) (a*h + k) ≤ a*r + k ∧ a*r + k ≤ max (a*l + k) (a*h + k) := by
  by_cases pos : 0 ≤ a
  · have := Int.mul_le_mul_of_nonneg_left left pos
    have := Int.mul_le_mul_of_nonneg_left right pos
    omega
  · have := Int.mul_le_mul_of_nonpos_left (show a ≤ 0 by omega) left
    have := Int.mul_le_mul_of_nonpos_left (show a ≤ 0 by omega) right
    omega

theorem bounded (q : Range) (x : Linear) (p r : Int) (domain : q.covers p r) :
    (bounds q x).1 ≤ x.eval p r ∧ x.eval p r ≤ (bounds q x).2 := by
  obtain ⟨lo, hi, nonneg, room, start⟩ := domain
  have near := between x.r x.k q.lo r q.hi lo hi
  unfold bounds Linear.eval
  cases h : q.start with
  | true =>
    rw [start h]
    simp only [↓reduceIte, Int.mul_zero, Int.add_zero]
    omega
  | false =>
    have far := between (x.r - x.p) (x.k + x.p*limit) q.lo r q.hi lo hi
    have inside := between x.p (x.r*r + x.k) 0 p (limit - r) nonneg (by omega)
    simp only [Bool.false_eq_true, ↓reduceIte, Int.mul_zero, Int.sub_mul, Int.mul_sub] at *
    omega

theorem no_wrap (q : Range) (x : Linear) (p r : Int) (domain : q.covers p r)
    (ok : fits q x = true) : 0 ≤ x.eval p r ∧ x.eval p r < 4294967296 := by
  have := bounded q x p r domain
  simp only [fits, decide_eq_true_eq] at ok
  omega

theorem same_value (q : Range) (x y : Linear) (p r : Int) (domain : q.covers p r)
    (ok : same q x y = true) : x.eval p r = y.eval p r := by
  have bound := bounded q (x.sub y) p r domain
  simp only [same, beq_iff_eq] at ok
  rw [ok] at bound
  simp only [Linear.eval, Linear.sub, Int.sub_mul] at *
  omega

-- The checker accepted a row transfer. Locate the entire 32-byte
-- window in the original array, for every represented pair (p,r).
theorem transfer_window (c : Code) (q : Range) (s t : State) (p r : Int)
    (domain : q.covers p r) (ok : transfers c q s = some t) :
    ∃ x, s.get c.input = .ptr x ∧ x.eval p r = 32*(p + s.seen) ∧
      0 ≤ x.eval p r ∧ x.eval p r + 32 ≤ 32*(p+r) := by
  unfold transfers at ok
  cases ptr : s.get c.input <;> simp [ptr, guard] at ok
  rename_i x
  split at ok <;> try contradiction
  next valid =>
    let expected : Linear := ⟨if q.start then 0 else 32, 0, 32*s.seen⟩
    have address : bounds q (x.sub expected) = (0,0) := by
      by_cases h : bounds q (x.sub expected) = (0,0)
      · exact h
      · unfold expected at h
        simp [h] at ok
        contradiction
    have eq := same_value q x expected p r domain (by simpa only [same, beq_iff_eq] using address)
    have ⟨lo, _, first, _, init⟩ := domain
    refine ⟨x, rfl, ?_⟩
    rw [eq]
    cases h : q.start with
    | false => simp [expected, Linear.eval, h]; omega
    | true => rw [init h]; simp [expected, Linear.eval, h]; omega

end Fold.Image
