import Validator.Showcase.LexerLeaf.Scanners.NumberModel

/-!
[inferred] Signed evaluation and byte subtraction certificates for numeric phases.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded numeric machine arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem number_signed_lt_nat (x y : Nat) (hx : x ≤ 16777214) (hy : y ≤ 16777214) :
    evalBinary .lt .signed (u64 x) (u64 y) = .ok (.bool (decide (x < y))) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,number_nat_toInt x hx,number_nat_toInt y hy]

 theorem number_signed_lt (x y : Int) (hx : SignedRange64 x) (hy : SignedRange64 y) :
    evalBinary .lt .signed (i64 x) (i64 y) = .ok (.bool (decide (x < y))) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,i64,signed64_roundtrip hx,signed64_roundtrip hy]

 theorem number_signed_gt (x y : Int) (hx : SignedRange64 x) (hy : SignedRange64 y) :
    evalBinary .gt .signed (i64 x) (i64 y) = .ok (.bool (decide (x > y))) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,i64,signed64_roundtrip hx,signed64_roundtrip hy]

 theorem number_signed_ge (x y : Int) (hx : SignedRange64 x) (hy : SignedRange64 y) :
    evalBinary .ge .signed (i64 x) (i64 y) = .ok (.bool (decide (x ≥ y))) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,i64,signed64_roundtrip hx,signed64_roundtrip hy]

 theorem number_u8_sub_guard (x : Nat) (lo : 48 ≤ x) (hi : x ≤ 57) :
    safeResult .sub .unsigned (u8 x) (u8 48) 0 255 = .ok true := by
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,u8,Nat.mod_eq_of_lt (show x < 256 by omega)]
  omega

 theorem number_ofNat8_sub (x : Nat) (lo : 48 ≤ x) (hi : x ≤ 57) :
    BitVec.ofNat 8 x - (48 : BitVec 8) = BitVec.ofNat 8 (x-48) := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_sub_of_le (by apply BitVec.le_def.mpr; simp (disch := omega) [Nat.mod_eq_of_lt]; omega)]
  simp (disch := omega) [Nat.mod_eq_of_lt]

 theorem number_signed_mul_nat (x : Nat) :
    evalBinary .mul .signed (u64 x) (u64 10) = .ok (u64 (x*10)) := by
  simp only [u64,eval_signed_mul,← BitVec.ofNat_mul]

 theorem number_signed_add_nat (x y : Nat) :
    evalBinary .add .signed (u64 x) (u64 y) = .ok (u64 (x+y)) := by
  simp only [u64,eval_signed_add,← BitVec.ofNat_add]

 theorem number_i64_eq (x y : Int) (hx : SignedRange64 x) (hy : SignedRange64 y) :
    evalBinary .eq .signed (i64 x) (i64 y) = .ok (.bool (decide (x = y))) := by
  rw [i64,i64,eval_signed_eq]
  have eqiff : BitVec.ofInt 64 x = BitVec.ofInt 64 y ↔ x = y := by
    constructor
    · intro he
      have h := congrArg BitVec.toInt he
      simpa only [signed64_roundtrip hx,signed64_roundtrip hy] using h
    · intro he; rw [he]
  change Except.ok (Value.bool ((BitVec.ofInt 64 x) == BitVec.ofInt 64 y)) = _
  apply congrArg (fun b => Except.ok (Value.bool b))
  by_cases he : x = y
  · subst y; simp
  · rw [show decide (x = y) = false by simp [he]]
    exact beq_eq_false_iff_ne.mpr (fun hv => he (eqiff.mp hv))

#print axioms number_u8_sub_guard
end Validator.Showcase.FragmentV1.Lexer.Scanners
