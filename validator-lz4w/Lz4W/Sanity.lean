import Lz4W.Abstract
import Lz4W.Statement

/-! [observed] Kernel examples exercise the model's phase interpreter and the
headline's refusal projection. General adequacy is Abstract.run_eq_decode.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — strict boundary examples.
-/
namespace Lz4W

private def block : ByteArray := ⟨#[0x1f, 0x78, 1, 0, 0, 0x50, 0x61, 0x62, 0x63, 0x64, 0x65]⟩
private def output : ByteArray := ⟨Array.replicate 20 0x78 ++ #[0x61, 0x62, 0x63, 0x64, 0x65]⟩

theorem abstract_overlap : Abstract.run block 25 = some output := by decide +kernel

theorem abstract_exact_cap : Abstract.run block 24 = none := by decide +kernel

theorem abstract_spare_cap : Abstract.run block 100 = some output := by decide +kernel

theorem abstract_four_final_refuses :
    Abstract.run ⟨#[0x1f, 0x78, 1, 0, 0, 0x40, 0x61, 0x62, 0x63, 0x64]⟩ 100 = none := by
  decide +kernel

theorem abstract_zero_offset_refuses :
    Abstract.run ⟨#[0x14, 0, 0, 0, 0x50, 0x61, 0x62, 0x63, 0x64, 0x65]⟩ 14 = none := by
  decide +kernel

theorem abstract_zero_capacity : Abstract.run ⟨#[0]⟩ 0 = some ByteArray.empty := by decide +kernel

theorem abstract_noncanonical_empty : Abstract.run ⟨#[15]⟩ 0 = none := by decide +kernel

theorem abstract_final_nibble : Abstract.run ⟨#[15]⟩ 1 = some ByteArray.empty := by decide +kernel

theorem abstract_truncated_extension : Abstract.run ⟨#[0xf0, 255]⟩ 1000 = none := by decide +kernel

theorem abstract_input_empty : Abstract.run ByteArray.empty 1 = none := by decide +kernel

/-- [observed] The refusal value is distinct from every permitted success.
This is why w0=-1 iff none does not need a signed-integer convention. -/
theorem resultWord_success_ne_refusal (out : ByteArray) (h : out.size ≤ Lz4Spec.maxBytes) :
    resultWord (some out) ≠ 0xffffffff := by
  intro eq
  have hn := congrArg BitVec.toNat eq
  change out.size % (2 ^ 32) = 4294967295 at hn
  unfold Lz4Spec.maxBytes at h
  have small : out.size < 2 ^ 32 := by omega
  rw [Nat.mod_eq_of_lt small] at hn
  omega

#print axioms abstract_overlap
#print axioms resultWord_success_ne_refusal
end Lz4W
