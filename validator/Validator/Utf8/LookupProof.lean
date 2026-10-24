import Validator.Utf8.ByteProof
import Validator.Utf8.Grammar
import Validator.Utf8.LayerChunks

/-!
[inferred] Composition of literal vector lanes, finite local obligations,
row grammar, and arbitrary-length block recursion.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — algorithm acceptance iff the byte specification.
-/
namespace Validator.Utf8
open Showcase

theorem scalar_correct (bs : List Byte) : scanByte 0 0 0 bs = Spec.valid bs := by
  rw [scan_class]
  change scan 0 0 0 (bs.map classify) = _
  have h := scan_run (bs.map classify) 0 0 0 0 (by decide)
  change scan 0 0 0 (bs.map classify) = run 0 (bs.map classify) at h
  rw [h, run_grammar, grammar_spec]
  exact valid_classify bs

theorem spec_append_zeros (bs : List Byte) (n : Nat) :
    Spec.valid (bs ++ List.replicate n 0) = Spec.valid bs := by
  rw [← valid_classify (bs ++ List.replicate n 0), ← valid_classify bs]
  change classValid ((bs ++ List.replicate n 0).map classify) = classValid (bs.map classify)
  rw [← grammar_spec, ← grammar_spec, ← run_grammar, ← run_grammar]
  simp only [List.map_append, List.map_replicate]
  exact run_append_zeros 0 (bs.map classify) n

namespace Lookup

theorem blocks_scalar (previous : V128) (bs : List Byte) :
    blocks previous bs =
      scanByte (lane previous 13) (lane previous 14) (lane previous 15) (Layer.flatten bs) := by
  rw [blocks, Layer.flatten]
  by_cases he : bs.isEmpty = true
  · simp only [he, ↓reduceIte, scanByte]
    exact block_done previous
  · simp only [he, Bool.false_eq_true, ↓reduceIte]
    rw [blocks_scalar (load bs) (bs.drop 16)]
    rw [← Layer.packed_bytes]
    exact block_scan previous (load bs) (Layer.flatten (bs.drop 16))
termination_by bs.length
decreasing_by
  have hn : bs.length > 0 := by cases bs <;> simp_all
  simp only [List.length_drop]; omega

/-- [inferred] Every finite byte list, including empty and truncated input.
No restriction is imposed on input length or bytes. -/
theorem correct (bs : List Byte) : valid bs = Spec.valid bs := by
  rw [valid, blocks_scalar]
  rw [lane_splat 0 13 (by decide), lane_splat 0 14 (by decide), lane_splat 0 15 (by decide)]
  rw [scalar_correct, Layer.flatten_eq, spec_append_zeros]

/-- [inferred] Arbitrary caller padding, of the contract's size or any other
size, cannot affect the result because only copied input bytes are read. -/
theorem correct_with_padding (bs padding : List Byte) :
    validate bs padding = Spec.valid bs := correct bs

theorem accepts_iff (bs : List Byte) : valid bs = true ↔ Spec.valid bs = true := by
  rw [correct]

#print axioms correct
#print axioms correct_with_padding
#print axioms local_step
#print axioms block_scan

end Lookup
end Validator.Utf8
