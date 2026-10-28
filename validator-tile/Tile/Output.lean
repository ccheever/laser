import Std

namespace Tile.Output

-- @ref LLP 0010#574-if-the-tile-compiler-is-built — [inferred] one program owns each output tile, including partial edge tiles.

/-- Ceiling division, valid also when the output extent is zero. -/
def gridSize (extent tile : Nat) : Nat := (extent + tile - 1) / tile

/-- Program coordinates followed by local coordinates. -/
structure Point where
  pm : Nat
  pn : Nat
  i : Nat
  j : Nat
  deriving DecidableEq, Repr

def address (BM BN : Nat) (p : Point) : Nat × Nat :=
  (p.pm * BM + p.i, p.pn * BN + p.j)

def Valid (M N BM BN : Nat) (p : Point) : Prop :=
  p.pm < gridSize M BM ∧ p.pn < gridSize N BN ∧
  p.i < BM ∧ p.j < BN ∧ (address BM BN p).1 < M ∧ (address BM BN p).2 < N

/-- Quotient and remainder recover the unique tile and local coordinate. -/
theorem coordinate_unique {B p q i j : Nat} (hB : 0 < B)
    (hi : i < B) (hj : j < B) (h : p * B + i = q * B + j) : p = q ∧ i = j := by
  have hd := congrArg (· / B) h
  rw [Nat.add_comm (p * B), Nat.add_comm (q * B),
    Nat.add_mul_div_right _ _ hB, Nat.add_mul_div_right _ _ hB] at hd
  simp only [Nat.div_eq_of_lt hi, Nat.div_eq_of_lt hj, Nat.zero_add] at hd
  constructor
  · exact hd
  · subst q; omega

theorem address_injective {M N BM BN : Nat} (hBM : 0 < BM) (hBN : 0 < BN)
    {p q : Point} (hp : Valid M N BM BN p) (hq : Valid M N BM BN q)
    (h : address BM BN p = address BM BN q) : p = q := by
  have hr := coordinate_unique hBM hp.2.2.1 hq.2.2.1 (congrArg Prod.fst h)
  have hc := coordinate_unique hBN hp.2.2.2.1 hq.2.2.2.1 (congrArg Prod.snd h)
  cases p; cases q
  simp_all

theorem quotient_in_grid {r M B : Nat} (hB : 0 < B) (hr : r < M) :
    r / B < gridSize M B := by
  unfold gridSize
  apply (Nat.div_lt_iff_lt_mul hB).2
  have hd := Nat.mod_add_div (M + B - 1) B
  have hm := Nat.mod_lt (M + B - 1) hB
  rw [Nat.mul_comm B] at hd
  omega

def owner (BM BN r c : Nat) : Point := ⟨r / BM, c / BN, r % BM, c % BN⟩

theorem owner_address (BM BN r c : Nat) : address BM BN (owner BM BN r c) = (r, c) := by
  apply Prod.ext
  · exact (Nat.add_comm ..).trans ((Nat.mul_comm .. ▸ Nat.mod_add_div r BM))
  · exact (Nat.add_comm ..).trans ((Nat.mul_comm .. ▸ Nat.mod_add_div c BN))

theorem owner_valid {M N BM BN r c : Nat} (hBM : 0 < BM) (hBN : 0 < BN)
    (hr : r < M) (hc : c < N) : Valid M N BM BN (owner BM BN r c) := by
  refine ⟨quotient_in_grid hBM hr, quotient_in_grid hBN hc,
    Nat.mod_lt r hBM, Nat.mod_lt c hBN, ?_⟩
  rw [owner_address]
  exact ⟨hr, hc⟩

theorem exactly_one_owner {M N BM BN r c : Nat} (hBM : 0 < BM) (hBN : 0 < BN)
    (hr : r < M) (hc : c < N) :
    ∃ p, Valid M N BM BN p ∧ address BM BN p = (r, c) ∧
      ∀ q, Valid M N BM BN q → address BM BN q = (r, c) → q = p := by
  refine ⟨owner BM BN r c, owner_valid hBM hBN hr hc, owner_address BM BN r c, ?_⟩
  intro q hq ha
  exact address_injective hBM hBN hq (owner_valid hBM hBN hr hc)
    (ha.trans (owner_address BM BN r c).symm)

end Tile.Output
