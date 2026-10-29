import SShape.Split.Safety.Local
import Validator.Lower.Conditions

/-!
[inferred] These identities cover every 64-bit operand, including wide byte
homes and values outside ASCII. They avoid assuming a byte origin merely to
interpret one of the four pure classifiers.
-- @ref LLP 0002.003#34-producers — connect the arithmetic predicate to the unsigned source comparisons.
-/
namespace SShape.Split.Safety
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def subFlags (x y : Addr) : Flags := (addWithCarry x (~~~y) true).2

theorem subtract_value (x y : Addr) : (addWithCarry x (~~~y) true).1 = x-y := Lower.sub_value x y

@[simp] theorem compare_eq (x y : Addr) : condition (subFlags x y) 0#4 = (x == y) := by
  rw [←show Lower.condCode .eq = 0#4 from by decide +kernel]
  exact Lower.condition_sub .eq x y
@[simp] theorem compare_ne (x y : Addr) : condition (subFlags x y) 1#4 = (x != y) := by
  rw [←show Lower.condCode .ne = 1#4 from by decide +kernel]
  exact Lower.condition_sub .ne x y
@[simp] theorem compare_lo (x y : Addr) : condition (subFlags x y) 3#4 = !(y.ule x) := by
  simp [subFlags,condition,Lower.sub_carry,BitVec.ule_eq_decide_le]
@[simp] theorem compare_ls (x y : Addr) : condition (subFlags x y) 9#4 = x.ule y := by
  rw [←show Lower.condCode .ls = 9#4 from by decide +kernel]
  simpa only [subFlags,BitVec.ule_eq_decide_le] using Lower.condition_sub .ls x y
@[simp] theorem compare_hi (x y : Addr) : condition (subFlags x y) 8#4 = !(x.ule y) := by
  have inverse : condition (subFlags x y) 8#4 = !condition (subFlags x y) (9#4) := by simp [condition]
  rw [inverse,compare_ls]

@[simp] theorem compare_eq_raw (x y : Addr) : condition (addWithCarry x (~~~y) true).2 0#4 = (x == y) := compare_eq x y
@[simp] theorem compare_ne_raw (x y : Addr) : condition (addWithCarry x (~~~y) true).2 1#4 = (x != y) := compare_ne x y
@[simp] theorem compare_lo_raw (x y : Addr) : condition (addWithCarry x (~~~y) true).2 3#4 = !(y.ule x) := compare_lo x y
@[simp] theorem compare_hi_raw (x y : Addr) : condition (addWithCarry x (~~~y) true).2 8#4 = !(x.ule y) := compare_hi x y
@[simp] theorem compare_ls_raw (x y : Addr) : condition (addWithCarry x (~~~y) true).2 9#4 = x.ule y := compare_ls x y

@[simp] theorem subtract_complement (x complement : Addr) : (addWithCarry x complement true).1 = x-(~~~complement) := by
  simpa only [BitVec.not_not] using subtract_value x (~~~complement)
@[simp] theorem compare_eq_any (x complement : Addr) : condition (addWithCarry x complement true).2 0#4 = (x == ~~~complement) := by
  simpa only [BitVec.not_not] using compare_eq_raw x (~~~complement)
@[simp] theorem compare_ne_any (x complement : Addr) : condition (addWithCarry x complement true).2 1#4 = (x != ~~~complement) := by
  simpa only [BitVec.not_not] using compare_ne_raw x (~~~complement)
@[simp] theorem compare_lo_any (x complement : Addr) : condition (addWithCarry x complement true).2 3#4 = !((~~~complement).ule x) := by
  simpa only [BitVec.not_not] using compare_lo_raw x (~~~complement)
@[simp] theorem compare_hi_any (x complement : Addr) : condition (addWithCarry x complement true).2 8#4 = !(x.ule (~~~complement)) := by
  simpa only [BitVec.not_not] using compare_hi_raw x (~~~complement)
@[simp] theorem compare_ls_any (x complement : Addr) : condition (addWithCarry x complement true).2 9#4 = x.ule (~~~complement) := by
  simpa only [BitVec.not_not] using compare_ls_raw x (~~~complement)

@[simp] theorem compare_hs_any (x complement : Addr) :
    condition (addWithCarry x complement true).2 2#4 = (~~~complement).ule x := by
  have inverse : condition (addWithCarry x complement true).2 2#4 =
      !condition (addWithCarry x complement true).2 3#4 := by simp [condition]
  rw [inverse,compare_lo_any,Bool.not_not]

private theorem ascii_bytes : ∀ byte : Fin 256,
    let x := BitVec.ofNat 64 byte.val
    ((x ||| 32)-97).ule 25 = ((65 : Addr).ule x && x.ule 90 || (97 : Addr).ule x && x.ule 122) := by
  decide +kernel

theorem ascii_fold (x : Addr) :
    ((x ||| 32)-97).ule 25 = ((65 : Addr).ule x && x.ule 90 || (97 : Addr).ule x && x.ule 122) := by
  by_cases small : x.toNat < 256
  · simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using ascii_bytes ⟨x.toNat,small⟩
  · have grows : x.toNat ≤ (x ||| 32).toNat := by
      rw [BitVec.toNat_or]
      exact Nat.left_le_or
    have interval := ScalarLemmas.interval (x ||| 32) 97 122 (by decide)
    change ((97 : Addr).ule (x ||| 32) && (x ||| 32).ule 122) = ((x ||| 32)-97).ule 25 at interval
    rw [←interval]
    have a : x.ule 90 = false := by simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not]; change ¬x.toNat ≤ 90; omega
    have b : x.ule 122 = false := by simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not]; change ¬x.toNat ≤ 122; omega
    have c : (x ||| 32).ule 122 = false := by simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not]; change ¬(x ||| 32).toNat ≤ 122; omega
    simp only [a,b,c,Bool.and_false,Bool.or_false]

@[simp] theorem ascii_fold_literal (x : Addr) :
    ((x ||| 32#64)-97#64).ule 25#64 =
      ((65#64).ule x && x.ule 90#64 || (97#64).ule x && x.ule 122#64) := by
  simpa only [show (32 : Addr) = 32#64 from by decide +kernel,
    show (97 : Addr) = 97#64 from by decide +kernel,show (25 : Addr) = 25#64 from by decide +kernel,
    show (65 : Addr) = 65#64 from by decide +kernel,show (90 : Addr) = 90#64 from by decide +kernel,
    show (122 : Addr) = 122#64 from by decide +kernel] using ascii_fold x

@[simp] theorem digit_fold_literal (x : Addr) :
    (x-48#64).ule 9#64 = ((48#64).ule x && x.ule 57#64) := by
  have interval := ScalarLemmas.interval x 48#64 57#64 (by decide +kernel)
  rw [show (57#64-48#64) = 9#64 from by decide +kernel] at interval
  exact interval.symm

#print axioms ascii_fold
end SShape.Split.Safety
