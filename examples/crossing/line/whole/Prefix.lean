-- @ref LLP 0049.019.003#revision — mathematical obligations shared
-- across append, rollback and search. Slot i-1 holds the end at i.
-- This model uses unbounded naturals, not machine instructions.
namespace Line
abbrev Series := Nat → Nat

def total (a : Series) : Nat → Nat
  | 0 => 0
  | n+1 => total a n + a n

def Valid (a ends : Series) (n : Nat) : Prop :=
  ∀ i, i ≤ n → ends i = total a i

variable {a e : Series} {n : Nat}

theorem rollback (v : Valid a e n) (k : Nat) (h : k ≤ n) : Valid a e k :=
  fun i hi => v i (Nat.le_trans hi h)

-- A caller can change every uncommitted advance. Old ends are enough.
theorem append (v : Valid a e n) (next : Series)
    (keep : ∀ i, i ≤ n → next i = e i)
    (write : next (n+1) = e n + a n) : Valid a next (n+1) := by
  intro i hi
  by_cases q : i = n+1
  · subst i
    rw [write, v n (Nat.le_refl _), total]
  · have h : i ≤ n := by omega
    rw [keep i h, v i h]

theorem increasing (a : Series) (i j : Nat) (h : i ≤ j) :
    total a i ≤ total a j := by
  induction j with
  | zero => simp [show i = 0 by omega]
  | succ j ih =>
    by_cases q : i = j+1
    · exact Nat.le_of_eq (congrArg (total a) q)
    · have h' := ih (by omega)
      rw [total]
      omega

-- Checking only the last exact sum is sufficient for every nonempty
-- block, even with zeros or a smaller limit on a subsequent call.
theorem acceptBlock (a : Series) (start len limit : Nat) (h : 0 < len) :
    total a (start+len) ≤ limit ↔
      ∀ i, start < i → i ≤ start+len → total a i ≤ limit := by
  constructor
  · exact fun ok i _ hi => Nat.le_trans (increasing a i _ hi) ok
  · exact fun ok => ok (start+len) (by omega) (Nat.le_refl _)

theorem ordered (v : Valid a e n) {i j : Nat} (h : i ≤ j) (b : j ≤ n) :
    e i ≤ e j := by
  rw [v i (by omega), v j b]
  exact increasing a i j h

-- Count the accepted ends in the half-open window starting at offset.
def rank (ends : Series) (x offset : Nat) : Nat → Nat
  | 0 => 0
  | m+1 => rank ends x offset m + if ends (offset+m+1) ≤ x then 1 else 0

theorem splitRank (e : Series) (x offset left right : Nat) :
    rank e x offset (left+right) =
      rank e x offset left + rank e x (offset+left) right := by
  induction right with
  | zero => simp [rank]
  | succ r ih => rw [Nat.add_succ, rank, rank, ih, Nat.add_assoc, Nat.add_assoc offset left]

theorem allLeft (v : Valid a e n) (x o l : Nat)
    (ok : o+l ≤ n) (fits : e (o+l) ≤ x) : rank e x o l = l := by
  induction l with
  | zero => rfl
  | succ l ih =>
    have h := Nat.le_trans (ordered v (show o+l ≤ o+(l+1) by omega) ok) fits
    rw [rank, ih (by omega) h, Nat.add_assoc o l 1, ite_eq_left fits]

theorem noRight (v : Valid a e n) (x o l : Nat)
    (ok : o+l ≤ n) (miss : x < e (o+1)) : rank e x o l = 0 := by
  induction l with
  | zero => rfl
  | succ l ih =>
    have h := Nat.lt_of_lt_of_le miss (ordered v (show o+1 ≤ o+l+1 by omega) (by omega))
    rw [rank, ih (by omega), ite_eq_right (by omega)]

-- Both ordinary binary search and a manually scheduled sequence can
-- choose any partition. A successful last-left probe consumes the left.
theorem narrow (v : Valid a e n) (x o l r : Nat) (ok : o+(l+r) ≤ n) :
    rank e x o (l+r) =
      if e (o+l) ≤ x then l + rank e x (o+l) r else rank e x o l := by
  rw [splitRank]
  split
  · rename_i h
    rw [allLeft v x o l (by omega) h]
  · rename_i miss
    by_cases z : r = 0
    · simp [z, rank]
    · have h := ordered v (show o+l ≤ o+l+1 by omega) (by omega)
      rw [noRight v x (o+l) r (by omega) (by omega), Nat.add_zero]

-- Overlapping windows at the same offset rule as the winning search.
-- A single comparison reduces any length in [p,2p) to exactly p.
theorem overlap (v : Valid a e n) (x d p : Nat) (shape : d+p=n) (short : d<p) :
    rank e x 0 n =
      if e (d+1) ≤ x then d + rank e x d p else rank e x 0 p := by
  split
  · rename_i h
    have fit := Nat.le_trans (ordered v (show 0+d ≤ d+1 by omega) (by omega)) h
    rw [← shape, splitRank, allLeft v x 0 d (by omega) fit, Nat.zero_add]
  · rename_i miss
    by_cases z : d=0
    · simp [show n=p by omega]
    · have h := ordered v (show d+1 ≤ p+1 by omega) (by omega)
      rw [show n=p+d by omega, splitRank, Nat.zero_add,
          noRight v x p d (by omega) (by omega), Nat.add_zero]

-- A real counterexample without the cross-call precondition.
def broken : Series := fun i => if i = 1 then 2 else 0
example : rank broken 1 0 4 = 3 ∧ 2 + rank broken 1 2 2 = 4 := by decide
#print axioms append
#print axioms acceptBlock
#print axioms narrow
#print axioms overlap
end Line
