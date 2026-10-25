import Validator.Lower.FragmentV1Alloc.EncodingProof
import Validator.Lower.FragmentV1Alloc.PlacementProof

-- @ref LLP 0002.003#34-producers — reuse checked encoding to establish the linear decoder predicate.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

theorem encodeInstructions_decodePrefix (instructions : List Arm64.Instr)
    (words : List (BitVec 32)) (h : encodeInstructions instructions = .ok words) :
    decodePrefix words instructions := by
  induction instructions generalizing words with
  | nil => simp [decodePrefix]
  | cons instruction instructions ih =>
    cases hc : Encode.checkedEncode instruction with
    | error e => simp [encodeInstructions, hc, bind, Except.bind] at h
    | ok word =>
      cases ht : encodeInstructions instructions with
      | error e => simp [encodeInstructions, hc, ht, bind, Except.bind] at h
      | ok tail =>
        have hw : words = word :: tail := by
          simpa [encodeInstructions, hc, ht, bind, Except.bind, pure, Except.pure] using h.symm
        subst words
        exact ⟨Encode.checkedEncode_roundTrip instruction word hc, ih tail ht⟩

theorem decodePrefix_append (words extra : List (BitVec 32)) (instructions : List Arm64.Instr)
    (h : decodePrefix words instructions) : decodePrefix (words ++ extra) instructions := by
  induction instructions generalizing words with
  | nil => simp [decodePrefix]
  | cons instruction instructions ih =>
    cases words with
    | nil => cases h
    | cons word words => exact ⟨h.1, ih words h.2⟩

end Validator.Lower.FragmentV1Alloc
