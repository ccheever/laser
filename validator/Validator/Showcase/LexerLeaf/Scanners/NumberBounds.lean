import Validator.Showcase.LexerLeaf.Scanners.ThresholdInvoke
import Validator.Showcase.FragmentV1Rules.SignedArithmetic64

/-!
[inferred] Arithmetic facts for the remaining signed numeric-counter invariant.
These are supporting lemmas; this module does not assert number_overflows_contract.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — decimal syntax and numeric counter bounds.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
variable {a : EntryInput} {m : Mem} {begin finish d : Nat}

theorem decimal_digit_bounds (h : digitByte d = true) : 48 ≤ d ∧ d ≤ 57 := by
  simpa only [digitByte,Bool.and_eq_true,decide_eq_true_eq] using h

theorem number_slice_min_length (h : NumberSlice a m begin finish) : 3 ≤ finish-begin := by
  obtain ⟨hbegin,hfinish,whole,fraction,marker,sign,exponent,hwhole,hdigits,hfraction,hmarker,hsign,hexponent,hexpdigits,heq⟩ := h
  have hwl : 0 < whole.length := by cases whole <;> simp_all
  have hel : 0 < exponent.length := by cases exponent <;> simp_all
  have hml : marker.length = 1 := by rcases hmarker with rfl|rfl <;> rfl
  have hlen := congrArg List.length heq
  simp only [slice,List.length_map,List.length_range,List.length_append] at hlen
  omega

theorem exponent_accumulate_bound (old digit : Int) (hlo : 0 ≤ old) (hhi : old ≤ 65535)
    (dlo : 0 ≤ digit) (dhi : digit ≤ 9) : 0 ≤ old*10+digit ∧ old*10+digit ≤ 655359 := by omega

theorem exponent_signed_bound (exponent : Int) (lo : 0 ≤ exponent) (hi : exponent ≤ 655359) (negative : Bool) :
    -655359 ≤ (if negative then -exponent else exponent) ∧
      (if negative then -exponent else exponent) ≤ 655359 := by cases negative <;> simp only [Bool.false_eq_true,↓reduceIte] <;> omega

theorem number_order_bound (length : Nat) (integerDigits zeros exponent : Int)
    (ilo : 0 ≤ integerDigits) (ihi : integerDigits ≤ length)
    (zlo : 0 ≤ zeros) (zhi : zeros ≤ length) (elo : -655359 ≤ exponent) (ehi : exponent ≤ 655359) :
    -(Int.ofNat length)-655359 ≤ integerDigits-zeros+exponent ∧
      integerDigits-zeros+exponent ≤ Int.ofNat length+655359 := by
  change -(length : Int)-655359 ≤ integerDigits-zeros+exponent ∧ integerDigits-zeros+exponent ≤ (length : Int)+655359
  omega

theorem significant_padding_bound (length significant : Nat) (initial : significant ≤ length)
    (next : significant ≤ padded) (stop : padded ≤ max significant 309) : padded ≤ max length 309 := by omega

#print axioms number_slice_min_length
#print axioms number_order_bound
end Validator.Showcase.FragmentV1.Lexer.Scanners
