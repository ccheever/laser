import Derive.Json.Proofs.PrefixXor
import Init.Data.BitVec.Bitblast

-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — frozen D1 obligations

namespace Derive.Json.Proofs
open Derive Derive.Json Derive.Json.Block Derive.Json.Cert Derive.Bulk
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

private def minuend (p : Mask) : Mask := (p <<< 1) ||| oddBits
private def cin (p : Mask) (i : Nat) : Bool := BitVec.carry i (minuend p) (~~~p) true
private def core (p : Mask) : Mask := ((minuend p - p) ^^^ oddBits) ^^^ p

private theorem sub_bit (p : Mask) (i : Nat) (hi : i < 64) :
    (minuend p - p).getLsbD i =
      ((minuend p).getLsbD i ^^ (!p.getLsbD i ^^ cin p i)) := by
  rw [BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, ← BitVec.add_assoc]
  have h := BitVec.getLsbD_add_add_bool hi (minuend p) (~~~p) true
  have he : BitVec.setWidth 64 (BitVec.ofBool true) = 1#64 := by decide
  rw [he] at h
  simpa only [cin, BitVec.getLsbD_not, hi,
    decide_true, Bool.true_and] using h

private theorem odd_next (i : Nat) (hi : i + 1 < 64) :
    oddBits.getLsbD (i + 1) = !oddBits.getLsbD i := by
  have hc : oddBits <<< 1 = ~~~oddBits &&& ~~~(1#64) := by decide
  have h := congrArg (fun m : Mask => m.getLsbD (i + 1)) hc
  simp only [BitVec.getLsbD_shiftLeft, BitVec.getLsbD_and, BitVec.getLsbD_not,
    BitVec.getLsbD_one, hi, decide_true, show ¬i + 1 < 1 by omega,
    show i + 1 ≠ 0 by omega, decide_false, Bool.not_false, Bool.and_true,
    Bool.true_and, Nat.add_one_sub_one] at h
  have hh : oddBits.getLsbD i = !oddBits.getLsbD (i + 1) := by simpa using h
  simpa using (congrArg Bool.not hh).symm

private theorem core_bit (p : Mask) (i : Nat) (hi : i < 64) :
    (core p).getLsbD i =
      ((minuend p).getLsbD i ^^ (!p.getLsbD i ^^ cin p i) ^^ oddBits.getLsbD i ^^ p.getLsbD i) := by
  simp only [core, BitVec.getLsbD_xor, sub_bit p i hi]

private theorem core_zero (p : Mask) : (core p).getLsbD 0 = false := by
  rw [core_bit p 0 (by omega)]
  simp only [minuend, BitVec.getLsbD_or, BitVec.getLsbD_shiftLeft, cin,
    BitVec.carry_zero]
  have h : oddBits.getLsbD 0 = false := by decide
  simp only [h]
  cases p.getLsbD 0 <;> decide

private theorem core_next (p : Mask) (i : Nat) (hi : i + 1 < 64) :
    (core p).getLsbD (i + 1) = (p.getLsbD i && !(core p).getLsbD i) := by
  have ho := odd_next i hi
  have hc : cin p (i + 1) = Bool.atLeastTwo ((minuend p).getLsbD i) (!p.getLsbD i) (cin p i) := by
    simp only [cin, BitVec.carry_succ, BitVec.getLsbD_not, show i < 64 by omega,
      decide_true, Bool.true_and]
  have hm : (minuend p).getLsbD (i + 1) = (p.getLsbD i || oddBits.getLsbD (i + 1)) := by
    simp [minuend, hi, show i < 64 by omega]
  have set : oddBits.getLsbD i = true → (minuend p).getLsbD i = true := by
    intro he; simp only [minuend, BitVec.getLsbD_or, he, Bool.or_true]
  -- The preceding odd lane supplies this carry invariant directly, without induction.
  have inv : oddBits.getLsbD i = false →
      ((minuend p).getLsbD i || cin p i) = true := by
    intro he
    cases i with
    | zero => simp [cin]
    | succ j =>
      have hj : j + 1 < 64 := by omega
      have hjodd := odd_next j hj
      have hjtrue : oddBits.getLsbD j = true := by cases h : oddBits.getLsbD j <;> simp_all
      have ha : (minuend p).getLsbD j = true := by
        simp only [minuend, BitVec.getLsbD_or, hjtrue, Bool.or_true]
      have hb : (minuend p).getLsbD (j + 1) = p.getLsbD j := by
        simp only [minuend, BitVec.getLsbD_or, BitVec.getLsbD_shiftLeft, he,
          hj, decide_true, show ¬j + 1 < 1 by omega, decide_false, Bool.not_false,
          Bool.true_and, Bool.and_true, Nat.add_one_sub_one, Bool.or_false]
      rw [hb]
      simp only [cin, BitVec.carry_succ, ha, BitVec.getLsbD_not,
        show j < 64 by omega, decide_true, Bool.true_and, Bool.atLeastTwo_true_left]
      cases p.getLsbD j <;> simp
  rw [core_bit p (i + 1) hi, core_bit p i (by omega), hm, hc, ho]
  cases ho₀ : oddBits.getLsbD i <;>
    cases ha : (minuend p).getLsbD i <;> cases hp : p.getLsbD i <;>
    cases hp' : p.getLsbD (i + 1) <;> cases hk : cin p i <;>
    simp_all [Bool.atLeastTwo]

private def carryMask (c : Bool) : Mask := if c then 1 else 0

private theorem carry_bit (c : Bool) (i : Nat) :
    (carryMask c).getLsbD i = (c && decide (i = 0)) := by
  cases c
  · change (0#64).getLsbD i = _
    simp only [BitVec.getLsbD_zero, Bool.false_and]
  · change (1#64).getLsbD i = _
    simp only [BitVec.getLsbD_one, show 0 < 64 by omega, decide_true, Bool.true_and]

private theorem or_eq_and_not_xor (b c : Mask) : b ||| c = (b &&& ~~~c) ^^^ c := by
  ext i
  simp only [BitVec.getElem_or, BitVec.getElem_and, BitVec.getElem_not, BitVec.getElem_xor]
  cases b[i] <;> cases c[i] <;> decide

private theorem escapes_core (bs : Mask) (c : Bool) :
    (escapes bs c).1 = core (bs &&& ~~~carryMask c) ^^^ carryMask c := by
  change _ ^^^ (bs ||| carryMask c) = (_ ^^^ (bs &&& ~~~carryMask c)) ^^^ carryMask c
  rw [or_eq_and_not_xor bs (carryMask c)]
  exact (BitVec.xor_assoc _ _ _).symm

theorem escape_scan : O4_escape := by
  intro bs c
  let C := carryMask c
  let p := bs &&& ~~~C
  have hp (i : Nat) (hi : i < 64) : p.getLsbD i = (bs.getLsbD i && !(c && decide (i = 0))) := by
    simp only [p, C, BitVec.getLsbD_and, BitVec.getLsbD_not, carry_bit, hi,
      decide_true, Bool.true_and]
  have he (i : Nat) : (escapes bs c).1.getLsbD i = ((core p).getLsbD i ^^ (c && decide (i = 0))) := by
    rw [escapes_core, BitVec.getLsbD_xor, carry_bit]
  refine ⟨⟨?_, ?_⟩, ?_⟩
  · intro _; rw [he, core_zero]; simp
  · intro i hi
    rw [he (i + 1), he i, core_next p i hi, hp i (by omega)]
    simp only [show i + 1 ≠ 0 by omega, decide_false, Bool.and_false, Bool.xor_false]
    by_cases hi0 : i = 0
    · subst i
      simp only [core_zero]
      cases c <;> cases bs.getLsbD 0 <;> decide
    · simp only [hi0, decide_false, Bool.and_false, Bool.not_false, Bool.and_true,
        Bool.xor_false]
  · have hc : (carryMask c).getLsbD 63 = false := by rw [carry_bit]; simp
    change (_ &&& bs).getLsbD 63 = _
    simp only [BitVec.getLsbD_and]
    have he63 : (escapes bs c).1.getLsbD 63 =
        ((((minuend p - p) ^^^ oddBits).getLsbD 63) ^^ bs.getLsbD 63) := by
      change (_ ^^^ (bs ||| carryMask c)).getLsbD 63 = _
      simp only [BitVec.getLsbD_xor, BitVec.getLsbD_or, hc, Bool.or_false]
      rfl
    rw [he63]
    exact (show ∀ a b : Bool, (a && b) = (b && !(a ^^ b)) by decide) _ _

end Derive.Json.Proofs
