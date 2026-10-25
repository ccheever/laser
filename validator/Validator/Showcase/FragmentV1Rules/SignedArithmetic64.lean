import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!
[inferred] Mathematical signed-counter bounds discharge the actual 64-bit safe guards.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — signed machine arithmetic certificates.
-/
namespace Validator.Showcase.FragmentV1.Hoare
set_option backward.isDefEq.respectTransparency false

def SignedRange64 (x : Int) : Prop := -9223372036854775808 ≤ x ∧ x ≤ 9223372036854775807

theorem signed64_roundtrip (h : SignedRange64 x) : (BitVec.ofInt 64 x).toInt = x :=
  BitVec.toInt_ofInt_eq_self (by decide) (by have lo := h.1; omega) (by have hi := h.2; omega)

theorem safe_signed64_add (hx : SignedRange64 x) (hy : SignedRange64 y) (lo : lower ≤ x+y) (hi : x+y ≤ upper) :
    safeResult .add .signed (.bits .w64 (BitVec.ofInt 64 x)) (.bits .w64 (BitVec.ofInt 64 y)) lower upper = .ok true := by
  simp [safeResult,Value.asInt,integer,show (Signedness.signed == Signedness.signed) = true from rfl,
    Width.bits,signed64_roundtrip hx,signed64_roundtrip hy,lo,hi,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem safe_signed64_sub (hx : SignedRange64 x) (hy : SignedRange64 y) (lo : lower ≤ x-y) (hi : x-y ≤ upper) :
    safeResult .sub .signed (.bits .w64 (BitVec.ofInt 64 x)) (.bits .w64 (BitVec.ofInt 64 y)) lower upper = .ok true := by
  simp [safeResult,Value.asInt,integer,show (Signedness.signed == Signedness.signed) = true from rfl,
    Width.bits,signed64_roundtrip hx,signed64_roundtrip hy,lo,hi,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem safe_signed64_mul (hx : SignedRange64 x) (hy : SignedRange64 y) (lo : lower ≤ x*y) (hi : x*y ≤ upper) :
    safeResult .mul .signed (.bits .w64 (BitVec.ofInt 64 x)) (.bits .w64 (BitVec.ofInt 64 y)) lower upper = .ok true := by
  simp [safeResult,Value.asInt,integer,show (Signedness.signed == Signedness.signed) = true from rfl,
    Width.bits,signed64_roundtrip hx,signed64_roundtrip hy,lo,hi,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms safe_signed64_add
#print axioms safe_signed64_mul
end Validator.Showcase.FragmentV1.Hoare
