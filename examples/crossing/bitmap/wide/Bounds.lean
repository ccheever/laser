-- @ref LLP 0049.013.000#revision — expose the width at every merge.
import Entry

namespace Laser.Machine

def fits (k : Nat) (x : Word) (n : Nat) := ∀ i, i < 8/k → fieldNat k x i ≤ n
def amount (k : Nat) (x : Word) := fieldTotal k x (8/k)

theorem readField (v : Nat → Nat) (k i : Nat) (pos : 0 < k) (ok : i < 8/k) :
    fieldNat k (pack fun j => partByte k j (v (j/k))) i = v i % 2^(8*k) := by
  have room : k*i + k ≤ 8 := by
    have h := (Nat.le_div_iff_mul_le pos).mp (show i+1 ≤ 8/k by omega)
    rwa [Nat.add_mul, Nat.one_mul, Nat.mul_comm i] at h
  let x := BitVec.ofNat 64 (v i)
  have join (n : Nat) (hn : n ≤ k) :
      joinBytes (fun j => partByte k (k*i+j) (v ((k*i+j)/k))) n = joinBytes (lane x) n := by
    induction n with
    | zero => rfl
    | succ n ih =>
      rw [joinBytes, joinBytes, ih (by omega)]
      have lt : n < k := hn
      simp [partByte, Nat.mul_add_div pos, Nat.div_eq_of_lt lt, Nat.mod_eq_of_lt lt, x]
  rw [← element_pack _ _ _ room, element, join _ (by omega)]
  have repr : pack (lane x) = x := pack_word (fun _ => x) 0
  have eq := element_pack (lane x) k 0 (by simp; omega)
  rw [repr] at eq
  simp only [element, Nat.mul_zero, Nat.zero_add] at eq
  rw [eq]
  simp [fieldNat, x, Nat.mod_mod_of_dvd _ (Nat.pow_dvd_pow 2 (by omega : 8*k ≤ 64))]

theorem merge (k : Nat) (pos : 0 < k) (x y : Word) (a b : Nat)
    (hx : fits k x a) (hy : fits k y b) (lt : a+b < 2^(8*k)) :
    fits k (fieldAdd k x y) (a+b) ∧
    amount k (fieldAdd k x y) = amount k x + amount k y := by
  have step (i : Nat) (hi : i < 8/k) :
      fieldNat k (fieldAdd k x y) i = fieldNat k x i + fieldNat k y i := by
    exact (readField (fun j => fieldNat k x j + fieldNat k y j) k i pos hi).trans
      (Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt (Nat.add_le_add (hx i hi) (hy i hi)) lt))
  constructor
  · intro i hi
    rw [step _ hi]
    exact Nat.add_le_add (hx i hi) (hy i hi)
  · suffices ∀ n, n ≤ 8/k →
        fieldTotal k (fieldAdd k x y) n = fieldTotal k x n + fieldTotal k y n from
      this (8/k) (Nat.le_refl _)
    intro n hn
    induction n with
    | zero => rfl
    | succ n ih =>
      simp only [fieldTotal, step n (by omega), ih (by omega)]
      omega

theorem batch (k : Nat) (pos : 0 < k) (xs : List Word) (limit : Nat)
    (each : ∀ x ∈ xs, fits k x limit) (seed : Word) (n : Nat) (start : fits k seed n)
    (safe : n + xs.length * limit < 2^(8*k)) :
    fits k (xs.foldl (fieldAdd k) seed) (n + xs.length * limit) ∧
    amount k (xs.foldl (fieldAdd k) seed) = amount k seed + (xs.map (amount k)).sum := by
  induction xs generalizing seed n with
  | nil => simpa using start
  | cons x xs ih =>
    rw [List.length_cons, Nat.succ_mul] at safe
    obtain ⟨hx, rest⟩ := List.forall_mem_cons.mp each
    obtain ⟨hb, ht⟩ := merge k pos seed x n limit start hx (by omega)
    obtain ⟨bound, exactSum⟩ := ih rest _ (n+limit) hb (by omega)
    rw [List.foldl_cons, List.length_cons, Nat.succ_mul, List.map_cons, List.sum_cons]
    constructor
    · rw [show n + (xs.length * limit + limit) = n + limit + xs.length * limit by omega]
      exact bound
    · rw [exactSum, ht, Nat.add_assoc]

end Laser.Machine

namespace Laser.Machine.Caller.Pixels

abbrev finishBlock := fn0_2
abbrev oneBlock := fn0_1
abbrev state (i : Nat) (a : Word) := (i,a)
abbrev turn (f : Nat) (xs ys : List Word) :=
  fn0_3_turn1 (applyBlock portable) f xs.length xs ys
abbrev seed (_ : Word) : Word := 0

def count (w : Word) := byteTotal w 8

theorem bins (x : Word) (n : Nat) (ok : bounded x n) (safe : n+n < 65536) :
    fits 2 (pairSum 1 x) (n+n) ∧ amount 2 (pairSum 1 x) = byteTotal x 8 := by
  have h (i : Nat) (hi : i < 4) :
      fieldNat 2 (pairSum 1 x) i =
        (lane x (2*i)).toNat + (lane x (2*i+1)).toNat := by
    have eq (j : Nat) : fieldNat 1 x j = (lane x j).toNat := by
      simp [fieldNat, lane]
    refine (readField (fun j => fieldNat 1 x (2*j) +
      fieldNat 1 x (2*j+1)) 2 i (by decide) hi).trans ?_
    rw [eq, eq, Nat.mod_eq_of_lt]
    exact Nat.lt_of_le_of_lt (Nat.add_le_add (ok _ (by omega))
      (ok _ (by omega))) safe
  constructor
  · intro i hi
    rw [h _ hi]
    exact Nat.add_le_add (ok _ (by omega)) (ok _ (by omega))
  · change fieldTotal 2 _ 4 = _
    simp only [fieldTotal, h 0 (by decide), h 1 (by decide), h 2 (by decide),
      h 3 (by decide), byteTotal, Nat.add_assoc]

end Laser.Machine.Caller.Pixels
