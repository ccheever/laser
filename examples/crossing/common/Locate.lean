-- @ref LLP 0049.017.014#chunk-contracts
import Reach

namespace Locate
open Digits Wide Masks Route ScanLaw

theorem nibble (w : Word) (i j : Nat) :
    (digit w.toNat i).testBit j = (decide (j < 4) && w.getLsbD (j + 4*i)) := by
  change (w.toNat/(2^4)^i % (2^4)).testBit j = _
  rw [←Nat.pow_mul,Nat.testBit_mod_two_pow,Nat.testBit_div_two_pow]
  rfl

-- No assumption about the other three bits of the first nonzero nibble.
theorem position {w : Word} (nz : w ≠ 0) :
    w.reverse.clz >>> 2 = idx (first w) := by
  have bound : w.ctz.toNat < 64 := (BitVec.ctz_lt_iff_ne_zero.mpr nz)
  let j := w.ctz.toNat / 4
  have lt : j < 16 := by unfold j; omega
  have live : digit w.toNat j ≠ 0 := by
    intro zero
    have eq := nibble w j (w.ctz.toNat%4)
    rw [zero,Nat.zero_testBit,decide_eq_true (by omega),Bool.true_and,
      show w.ctz.toNat%4 + 4*j = w.ctz.toNat by unfold j;omega,
      BitVec.getLsbD_true_ctz_of_ne_zero nz] at eq
    contradiction
  have quiet (i : Nat) (hi : i < j) : digit w.toNat i = 0 := by
    apply Nat.eq_of_testBit_eq
    intro k
    rw [nibble,Nat.zero_testBit]
    by_cases small : k < 4
    · rw [BitVec.getLsbD_false_of_lt_ctz (by unfold j at hi;omega),Bool.and_false]
    · simp [small]
  have eq : first w = j := by
    unfold first
    rw [List.findIdx_eq (by simpa using lt)]
    constructor
    · rw [List.getElem_ofFn];simp [live]
    · intro i hi
      rw [List.getElem_ofFn];simp [quiet i hi]
  rw [eq,←BitVec.ctz_eq_reverse_clz]
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow,small (by omega)]

def code (v : Q) := Masks.result .delegate v
def bad := Digits.trigger .delegate
def seek (xs : List UInt8) := xs.findIdx bad

theorem skip (v : Q) : code v = 0 ↔ seek (List.ofFn v) = 16 := by
  rw [code,dispatch,seek]
  have h := List.findIdx_eq_length (xs := List.ofFn v) (p := bad)
  simpa only [bad,List.length_ofFn,triggerOff] using h.symm

theorem scanned (v : Q) (nz : code v ≠ 0) :
    (code v).reverse.clz >>> 2 = idx (seek (List.ofFn v)) := by
  rw [position nz,code,Digits.locate];rfl

end Locate
