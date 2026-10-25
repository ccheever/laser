import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!
[inferred] Targeted integer conversion and packed-field arithmetic facts.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked conversions and shifts.
-/
namespace Validator.Showcase.FragmentV1.Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

theorem unsigned_int (w : Width) (v : BitVec w.bits) :
    Value.asInt .unsigned (.bits w v) = .ok (Int.ofNat v.toNat) := by
  simp [Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,Pure.pure,Except.pure]

theorem unsigned_shl8 (v : BitVec 32) :
    evalBinary .shl .unsigned (.bits .w32 v) (.bits .w64 (BitVec.ofNat 64 8)) = .ok (.bits .w32 (v <<< 8)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Width.bits,Pure.pure,Except.pure] <;> rfl

theorem unsigned_or32 (x y : BitVec 32) :
    evalBinary .or .unsigned (.bits .w32 x) (.bits .w32 y) = .ok (.bits .w32 (x ||| y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Pure.pure,Except.pure] <;> rfl

theorem safe_shl8 (v : BitVec 32) (hv : v.toNat*256 ≤ 4294967295) :
    safeResult .shl .unsigned (.bits .w32 v) (.bits .w64 (BitVec.ofNat 64 8)) 0 4294967295 = .ok true := by
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asNat,
    Width.bits,show (BinOp.shl == BinOp.shl) = true from rfl]
  omega

theorem shift8_ofNat32 (n : Nat) :
    BitVec.ofNat 32 n <<< 8 = BitVec.ofNat 32 (256*n) := by
  apply BitVec.eq_of_toNat_eq
  simp [BitVec.toNat_shiftLeft,Nat.shiftLeft_eq,Nat.mul_mod,Nat.mul_comm]

theorem packed32_toNat (col kind : Nat) (hc : col ≤ 16777215) (hk : kind < 256) :
    (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind).toNat = 256*col+kind := by
  have hcb : 256*col < 2^32 := by omega
  have hkb : kind < 2^32 := by omega
  simp only [BitVec.toNat_or,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hcb,Nat.mod_eq_of_lt hkb]
  have hp := (Nat.shiftLeft_add_eq_or_of_lt (i := 8) hk col).symm
  simpa only [Nat.shiftLeft_eq,Nat.reducePow,Nat.mul_comm] using hp

#print axioms safe_shl8
#print axioms packed32_toNat
end Validator.Showcase.FragmentV1.Hoare
