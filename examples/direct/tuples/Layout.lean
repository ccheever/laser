import LaserCheck.RegionBlocks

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

-- Cover all distinct structure instructions in the seven listings.
-- Disambiguate transposed order even for a square tile.
example : vectorAccess 0x4cdf0800 == some (.tuple 0 0 16 4 4 4 true true) &&
    vectorAccess 0x4c9f2820 == some (.tuple 0 1 16 4 4 1 false true) &&
    vectorAccess 0x4c9f8c24 == some (.tuple 4 1 16 8 2 2 false true) &&
    vectorAccess 0x4c9f8c26 == some (.tuple 6 1 16 8 2 2 false true) &&
    vectorAccess 0x4cdf4000 == some (.tuple 0 0 16 1 3 3 true true) &&
    vectorAccess 0x4c9f0020 == some (.tuple 0 1 16 1 4 4 false true) &&
    ((List.finRange 4).map fun i => (offset i (1 : Fin 4) (0 : Fin 4)).val) == [4,20,36,52] &&
    ((List.finRange 4).map fun i => (offset (1 : Fin 4) i (0 : Fin 4)).val) == [16,20,24,28]
    := by decide +kernel

-- @ref LLP 0048.007#revision — use actual encodings for FCMP,
-- FMOV to x2, LDRB to w2 and a mismatched ST4 base in the evidence.
private def carries (w : Nat) (cursor := 16) :=
  let words := [0xf1000442,w,0x54ffffc1,0xd65f03c0]
  let code : List Site :=
    [⟨⟨2,16,0,0,0,[(1,[])]⟩,[]⟩,⟨⟨16,cursor,0,0,0,[(2,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(0,[2]),(3,[])]⟩,[]⟩,⟨⟨16,16,0,0,0,[]⟩,[]⟩]
  delayedDebit words code [⟨2,2,2,1,none,0,4,.down⟩] 2

example : carries 0x39400003 0 == some 2 &&
    carries 0x1e652080 == none && carries 0x9e660062 == none &&
    carries 0x39400002 0 == none &&
    !transfer [(1,true),(2,true)] [] 0 0x4c9f0040 ⟨16,1,0,64,64,[(1,[])]⟩ &&
    !transfer [(1,true),(2,true)] [] 0 0x4c9f0020 ⟨16,1,0,64,0,[(1,[])]⟩
    := by decide +kernel

end TupleLayout
