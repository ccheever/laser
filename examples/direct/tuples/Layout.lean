import LaserCheck.RegionCredits

-- @ref LLP 0048.006#revision — no omitted, duplicated or out-of-range
-- byte in either layout. This is a lemma about the requested byte map.
-- Execution of the source and hardware is compared independently.
namespace TupleLayout
open Laser.RegionCredits

def pack {m n : Nat} (i : Fin m) (j : Fin n) : Fin (m*n) :=
  ⟨i.val*n + j.val, by
    have h := Nat.mul_le_mul_right n (Nat.succ_le_of_lt i.isLt)
    rw [Nat.succ_mul] at h
    exact Nat.lt_of_lt_of_le (Nat.add_lt_add_left j.isLt _) h⟩

def split {m n : Nat} (h : 0 < n) (k : Fin (m*n)) : Fin m × Fin n :=
  (⟨k.val/n, (Nat.div_lt_iff_lt_mul h).mpr k.isLt⟩,
   ⟨k.val%n, Nat.mod_lt _ h⟩)

theorem split_pack {m n : Nat} (h : 0 < n) (i : Fin m) (j : Fin n) :
    split h (pack i j) = (i,j) := by
  apply Prod.ext <;> apply Fin.ext
  · change (i.val*n + j.val)/n = i.val
    rw [Nat.add_comm, Nat.mul_comm i.val, Nat.add_mul_div_left _ _ h,
        Nat.div_eq_of_lt j.isLt, Nat.zero_add]
  · change (i.val*n + j.val)%n = j.val
    rw [Nat.add_comm, Nat.mul_comm i.val, Nat.add_mul_mod_self_left,
        Nat.mod_eq_of_lt j.isLt]

theorem pack_split {m n : Nat} (h : 0 < n) (k : Fin (m*n)) :
    pack (split h k).1 (split h k).2 = k := by
  apply Fin.ext
  change k.val/n*n + k.val%n = k.val
  rw [Nat.mul_comm]
  exact Nat.div_add_mod _ _

-- Instantiate outer/inner with (register,lane) for LD1 / ST1
-- or (lane,register) for interleaved forms. Keep byte order.
def offset {m n bytes : Nat} (i : Fin m) (j : Fin n) (b : Fin bytes) :=
  pack (pack i j) b

theorem inverse {m n bytes : Nat} (h : 0 < n) (hb : 0 < bytes)
    (i : Fin m) (j : Fin n) (b : Fin bytes) :
    (split h (split hb (offset i j b)).1, (split hb (offset i j b)).2) = ((i,j),b) := by
  simp only [offset, split_pack]

theorem covers {m n bytes : Nat} (h : 0 < n) (hb : 0 < bytes)
    (k : Fin (m*n*bytes)) :
    ∃ i : Fin m, ∃ j : Fin n, ∃ b : Fin bytes, offset i j b = k := by
  refine ⟨(split h (split hb k).1).1, (split h (split hb k).1).2, (split hb k).2, ?_⟩
  simp only [offset, pack_split]

-- Decode each actual structure instruction in the two primary bodies.
-- Disambiguate transposed order even for a square tile.
example : vectorAccess 0x4cdf0800 == some (.tuple 0 0 16 4 4 4 true true) &&
    vectorAccess 0x4cdf4000 == some (.tuple 0 0 16 1 3 3 true true) &&
    vectorAccess 0x4c9f0020 == some (.tuple 0 1 16 1 4 4 false true) &&
    ((List.finRange 4).map fun i => (offset i (1 : Fin 4) (0 : Fin 4)).val) == [4,20,36,52] &&
    ((List.finRange 4).map fun i => (offset (1 : Fin 4) i (0 : Fin 4)).val) == [16,20,24,28]
    := by decide +kernel

end TupleLayout
