import Validator.Showcase.LexerLeaf.Scanners.NumberBounds

/-!
[inferred] Numeric invariant bounds imply the frozen signed arithmetic guards.
These are arithmetic certificates, not a proof of the numeric scanner's loop invariants.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded signed counters and saturated exponents.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option backward.isDefEq.respectTransparency false

theorem number_counter_add_guard (x : Int) (lo : 0 ≤ x) (hi : x ≤ 16777214) :
    safeResult .add .signed (.bits .w64 (BitVec.ofInt 64 x)) (.bits .w64 1)
      (-9223372036854775808) 9223372036854775807 = .ok true :=
  safe_signed64_add (x := x) (y := 1) (by constructor <;> omega) (by constructor <;> decide) (by omega) (by omega)

theorem number_exponent_mul_guard (exponent : Int) (lo : 0 ≤ exponent) (hi : exponent ≤ 65535) :
    safeResult .mul .signed (.bits .w64 (BitVec.ofInt 64 exponent)) (.bits .w64 10)
      (-9223372036854775808) 9223372036854775807 = .ok true :=
  safe_signed64_mul (x := exponent) (y := 10) (by constructor <;> omega) (by constructor <;> decide) (by omega) (by omega)

theorem number_exponent_add_guard (exponent digit : Int) (lo : 0 ≤ exponent) (hi : exponent ≤ 65535)
    (dlo : 0 ≤ digit) (dhi : digit ≤ 9) :
    safeResult .add .signed (.bits .w64 (BitVec.ofInt 64 (exponent*10))) (.bits .w64 (BitVec.ofInt 64 digit))
      (-9223372036854775808) 9223372036854775807 = .ok true :=
  safe_signed64_add (x := exponent*10) (y := digit) (by constructor <;> omega) (by constructor <;> omega) (by omega) (by omega)

theorem number_exponent_neg_guard (exponent : Int) (lo : 0 ≤ exponent) (hi : exponent ≤ 655359) :
    safeResult .sub .signed (.bits .w64 0) (.bits .w64 (BitVec.ofInt 64 exponent))
      (-9223372036854775808) 9223372036854775807 = .ok true :=
  safe_signed64_sub (x := 0) (y := exponent) (by constructor <;> decide) (by constructor <;> omega) (by omega) (by omega)

theorem number_order_sub_guard (length : Nat) (integerDigits zeros : Int) (hlength : length ≤ 16777214)
    (ilo : 0 ≤ integerDigits) (ihi : integerDigits ≤ length) (zlo : 0 ≤ zeros) (zhi : zeros ≤ length) :
    safeResult .sub .signed (.bits .w64 (BitVec.ofInt 64 integerDigits)) (.bits .w64 (BitVec.ofInt 64 zeros))
      (-9223372036854775808) 9223372036854775807 = .ok true :=
  safe_signed64_sub (by constructor <;> omega) (by constructor <;> omega) (by omega) (by omega)

theorem number_order_add_guard (length : Nat) (integerDigits zeros exponent : Int) (hlength : length ≤ 16777214)
    (ilo : 0 ≤ integerDigits) (ihi : integerDigits ≤ length) (zlo : 0 ≤ zeros) (zhi : zeros ≤ length)
    (elo : -655359 ≤ exponent) (ehi : exponent ≤ 655359) :
    safeResult .add .signed (.bits .w64 (BitVec.ofInt 64 (integerDigits-zeros))) (.bits .w64 (BitVec.ofInt 64 exponent))
      (-9223372036854775808) 9223372036854775807 = .ok true :=
  safe_signed64_add (by constructor <;> omega) (by constructor <;> omega) (by omega) (by omega)

#print axioms number_exponent_add_guard
#print axioms number_order_add_guard
end Validator.Showcase.FragmentV1.Lexer.Scanners
