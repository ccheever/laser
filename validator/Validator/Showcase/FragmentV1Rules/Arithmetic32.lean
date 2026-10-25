import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!
[inferred] Token depths use the unsigned 32-bit guards from the frozen IR.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit depth arithmetic guards.
-/
namespace Validator.Showcase.FragmentV1.Hoare
set_option backward.isDefEq.respectTransparency false

theorem ofNat32_sub (a b : Nat) (ha : a < 2^32) (hb : b ≤ a) :
    BitVec.ofNat 32 a - BitVec.ofNat 32 b = BitVec.ofNat 32 (a-b) := by
  have hbl : b < 2^32 := by omega
  have hd : a-b < 2^32 := by omega
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_sub_of_le (by
    apply BitVec.le_def.mpr
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt ha,Nat.mod_eq_of_lt hbl]
    exact hb)]
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt ha,Nat.mod_eq_of_lt hbl,Nat.mod_eq_of_lt hd]

theorem safe_u32_add (a b : Nat) (ha : a+b ≤ 4294967295) :
    safeResult .add .unsigned (.bits .w32 (BitVec.ofNat 32 a)) (.bits .w32 (BitVec.ofNat 32 b))
      0 4294967295 = .ok true := by
  have hal : a < 2^32 := by omega
  have hbl : b < 2^32 := by omega
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt hal,Nat.mod_eq_of_lt hbl]
  omega

theorem safe_u32_sub (a b : Nat) (hb : b ≤ a) (ha : a ≤ 4294967295) :
    safeResult .sub .unsigned (.bits .w32 (BitVec.ofNat 32 a)) (.bits .w32 (BitVec.ofNat 32 b))
      0 4294967295 = .ok true := by
  have hal : a < 2^32 := by omega
  have hbl : b < 2^32 := by omega
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt hal,Nat.mod_eq_of_lt hbl]
  constructor <;> omega

end Validator.Showcase.FragmentV1.Hoare
