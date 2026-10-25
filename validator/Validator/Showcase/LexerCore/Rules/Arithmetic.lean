import Validator.Showcase.LexerCore.Rules.Symbolic

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] Targeted unsigned scalar arithmetic normalization. Size arithmetic
is proved nonwrapping from mathematical bounds, rather than reducing a body.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — machine widths and explicit range checks.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

theorem bits_beq (x y : BitVec n) : (x == y) = decide (x.toNat = y.toNat) := by
  by_cases h : x = y
  · subst y; simp
  · have hn : x.toNat ≠ y.toNat := fun he => h (BitVec.toNat_inj.mp he)
    simp [h,hn]

theorem ofNat64_sub (a b : Nat) (ha : a < 2^64) (hb : b ≤ a) :
    BitVec.ofNat 64 a - BitVec.ofNat 64 b = BitVec.ofNat 64 (a-b) := by
  have hbl : b < 2^64 := by omega
  have hd : a-b < 2^64 := by omega
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_sub_of_le (by
    apply BitVec.le_def.mpr
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt ha,Nat.mod_eq_of_lt hbl]
    exact hb)]
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt ha,Nat.mod_eq_of_lt hbl,Nat.mod_eq_of_lt hd]

theorem unsigned_eq (w : Width) (x y : BitVec w.bits) :
    evalBinary .eq .unsigned (.bits w x) (.bits w y) = .ok (.bool (x == y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem unsigned_lt (w : Width) (x y : BitVec w.bits) :
    evalBinary .lt .unsigned (.bits w x) (.bits w y) = .ok (.bool (x.toNat < y.toNat)) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem unsigned_le (w : Width) (x y : BitVec w.bits) :
    evalBinary .le .unsigned (.bits w x) (.bits w y) = .ok (.bool (x.toNat ≤ y.toNat)) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem unsigned_gt (w : Width) (x y : BitVec w.bits) :
    evalBinary .gt .unsigned (.bits w x) (.bits w y) = .ok (.bool (x.toNat > y.toNat)) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem unsigned_ge (w : Width) (x y : BitVec w.bits) :
    evalBinary .ge .unsigned (.bits w x) (.bits w y) = .ok (.bool (x.toNat ≥ y.toNat)) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem unsigned_add (w : Width) (x y : BitVec w.bits) :
    evalBinary .add .unsigned (.bits w x) (.bits w y) = .ok (.bits w (x+y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem unsigned_sub (w : Width) (x y : BitVec w.bits) :
    evalBinary .sub .unsigned (.bits w x) (.bits w y) = .ok (.bits w (x-y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem safe_size_sub (a b : Nat) (hb : b ≤ a) (ha : a ≤ 9007199254740991) :
    safeResult .sub .unsigned (.bits .w64 (BitVec.ofNat 64 a)) (.bits .w64 (BitVec.ofNat 64 b))
      0 9007199254740991 = .ok true := by
  have hal : a < 2^64 := by omega
  have hbl : b < 2^64 := by omega
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt hal,Nat.mod_eq_of_lt hbl]
  constructor <;> omega

theorem safe_size_add (a b : Nat) (ha : a+b ≤ 9007199254740991) :
    safeResult .add .unsigned (.bits .w64 (BitVec.ofNat 64 a)) (.bits .w64 (BitVec.ofNat 64 b))
      0 9007199254740991 = .ok true := by
  have hal : a < 2^64 := by omega
  have hbl : b < 2^64 := by omega
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt hal,Nat.mod_eq_of_lt hbl]
  omega

#print axioms safe_size_sub
end Validator.Showcase.FragmentV1.Hoare.CoreRules
