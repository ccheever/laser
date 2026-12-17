-- @ref LLP 0049.002#revision — shared by unrelated K programs.
-- Append after the output of laser query region --value-input.
open Laser.Values
namespace Proof
set_option maxHeartbeats 4000000
set_option maxRecDepth 4000

theorem roundtrip {i : Nat} (h : i < 2^64) : (word i).toNat = i := by
  exact Nat.mod_eq_of_lt h

theorem addr {v : Arg} {i : Nat} (h : v.valid) (hi : i ≤ v.len) :
    (word (v.addr i)).toNat = v.addr i := by
  apply roundtrip
  unfold Arg.valid at h
  unfold Arg.addr at *
  omega

theorem small {n : Nat} (h : n < 2^32) : (word n).toNat = n := roundtrip (by omega)

theorem clear {n : Nat} (h : n < 2^32) (r : Word) :
    Arm.narrow (word (n + 2^32 * (r.toNat / 2^32))) = word n := by
  apply BitVec.eq_of_toNat_eq
  simp only [Arm.narrow, BitVec.toNat_setWidth, word, BitVec.toNat_ofNat]
  omega

theorem advance (v : Arg) (i : Nat) : word (v.addr i) + 8#64 = word (v.addr (i+1)) := by
  unfold Arg.addr word
  rw [show v.base + 8 * (i+1) = v.base + 8*i + 8 by omega]
  rw [BitVec.ofNat_add (v.base + 8*i) 8]

theorem dec (i : Nat) : word (i+1) - 1#64 = word i := by
  unfold word
  rw [BitVec.ofNat_add]
  exact BitVec.add_sub_cancel _ _

theorem nonzero {i : Nat} (lo : 0 < i) (hi : i < 2^32) : (word i == 0) = false := by
  have h := small hi
  simp only [beq_eq_false_iff_ne]
  intro eq
  rw [eq] at h
  simp at h
  omega

theorem less {i j : Nat} (hi : i < 2^32) (hj : j < 2^32) :
    word i < word j ↔ i < j := by
  simp only [BitVec.lt_def, small hi, small hj]

theorem permit {m : List Mode} (a : Args) (w : Bool) {j i : Nat} (mode : m[j]? = some .edit)
    (h : i < (a j).len) : allowed m a w ((a j).addr i) :=
  ⟨j,i,.inl mode,h,rfl⟩

theorem isZero {n : Nat} (bound : n < 2^32) : word n = 0#64 ↔ n = 0 := by
  have h := small bound
  constructor
  · intro eq
    rw [eq] at h
    simpa using h.symm
  · rintro rfl
    rfl

structure Pins where
  a : Nat
  b : Nat
  xa : 6 < a
  xb : 6 < b
  diff : a ≠ b

theorem Pins.separate (p : Pins) :
    p.a ≠ p.b ∧ p.b ≠ p.a ∧
    p.a ≠ 0 ∧ 0 ≠ p.a ∧ p.a ≠ 1 ∧ 1 ≠ p.a ∧
    p.a ≠ 2 ∧ 2 ≠ p.a ∧ p.a ≠ 3 ∧ 3 ≠ p.a ∧
    p.a ≠ 4 ∧ 4 ≠ p.a ∧ p.a ≠ 5 ∧ 5 ≠ p.a ∧
    p.a ≠ 6 ∧ 6 ≠ p.a ∧ p.b ≠ 0 ∧ 0 ≠ p.b ∧
    p.b ≠ 1 ∧ 1 ≠ p.b ∧ p.b ≠ 2 ∧ 2 ≠ p.b ∧
    p.b ≠ 3 ∧ 3 ≠ p.b ∧ p.b ≠ 4 ∧ 4 ≠ p.b ∧
    p.b ≠ 5 ∧ 5 ≠ p.b ∧ p.b ≠ 6 ∧ 6 ≠ p.b := by
  have ha := p.xa
  have hb := p.xb
  have ne := p.diff
  omega

def first : Pins := ⟨9,12,by decide,by decide,by decide⟩
def exchanged : Pins := ⟨12,9,by decide,by decide,by decide⟩

end Proof
