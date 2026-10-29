import Std

namespace Tile.Binary

/-- An exact dyadic: sign × integer significand × 2^exponent. Not necessarily normalized. -/
structure Number where
  negative : Bool
  significand : Nat
  exponent : Int
  deriving DecidableEq, Repr

def signed (x : Number) : Int :=
  if x.negative then -(x.significand : Int) else x.significand

def value (x : Number) : Rat := (signed x : Rat) * (2 : Rat) ^ x.exponent

def ofInt (z : Int) : Number := ⟨decide (z < 0), z.natAbs, 0⟩

def mul (x y : Number) : Number :=
  ⟨x.negative ^^ y.negative, x.significand * y.significand, x.exponent + y.exponent⟩

theorem ofInt_signed (z : Int) : signed (ofInt z) = z := by
  cases z with
  | ofNat n => simp [signed, ofInt, show ¬ (n : Int) < 0 by omega]
  | negSucc n => simp [signed, ofInt, show Int.negSucc n < 0 by omega]; rfl

theorem ofInt_value (z : Int) : value (ofInt z) = (z : Rat) := by
  change (signed (ofInt z) : Rat) * (2 : Rat) ^ (0 : Int) = _
  rw [ofInt_signed]
  simp

theorem mul_signed (x y : Number) : signed (mul x y) = signed x * signed y := by
  cases x with | mk sx mx ex =>
    cases y with | mk sy my ey =>
      cases sx <;> cases sy <;> simp [signed, mul, Int.natCast_mul, Int.mul_neg, Int.neg_mul]

theorem mul_value (x y : Number) : value (mul x y) = value x * value y := by
  change (signed (mul x y) : Rat) * (2 : Rat) ^ (x.exponent + y.exponent) = _
  rw [mul_signed, Rat.intCast_mul, Rat.zpow_add (by decide : (2 : Rat) ≠ 0)]
  unfold value
  grind

/-- A sufficient, unnormalized fp32 encoding certificate. The exponent is the
power of two multiplying the integer, so -149 includes subnormals and 104
is the exponent of a 24-bit significand at the largest finite binade. -/
def Fits32 (x : Number) : Prop :=
  x.significand < 2 ^ 24 ∧ -149 ≤ x.exponent ∧ x.exponent ≤ 104

def Representable32 (r : Rat) : Prop := ∃ x, Fits32 x ∧ value x = r

/-- Divide an unsigned significand by 2^drop, rounding nearest with even ties. -/
def roundShift (n drop : Nat) : Nat :=
  let divisor := 2 ^ drop
  let quotient := n / divisor
  let remainder := n % divisor
  if 2 * remainder > divisor ∨ (2 * remainder = divisor ∧ quotient % 2 = 1)
  then quotient + 1 else quotient

theorem roundShift_zero (n : Nat) : roundShift n 0 = n := by
  simp [roundShift, Nat.mod_one]

/-- Pure finite fp32 RNE model. Rebase exponents above 104 exactly, discard
excess precision or underflow bits, normalize a rounding carry, then detect
overflow. `none` denotes overflow; NaNs and infinite inputs are outside this
finite-dyadic interface. The sign is preserved even when rounding to zero. -/
def round32 (input : Number) : Option Number :=
  let x := if input.exponent > 104 then
      { input with significand := input.significand * 2 ^ (input.exponent - 104).toNat,
                   exponent := 104 }
    else input
  let drop := max (x.significand.log2 + 1 - 24) ((-149 - x.exponent).toNat)
  let n := roundShift x.significand drop
  let e := x.exponent + (drop : Int)
  let y := if n ≥ 2 ^ 24 then
      Number.mk x.negative (n / 2) (e + 1)
    else Number.mk x.negative n e
  if y.exponent > 104 then none else some y

theorem round32_exact {x : Number} (h : Fits32 x) : round32 x = some x := by
  rcases h with ⟨hs, hlo, hhi⟩
  have hl : x.significand.log2 < 24 := by
    by_cases hz : x.significand = 0
    · simp [hz]
    · exact (Nat.log2_lt hz).2 hs
  have hd : x.significand.log2 + 1 - 24 = 0 := by omega
  have he : (-149 - x.exponent).toNat = 0 := by omega
  have ho : ¬ x.exponent > 104 := by omega
  have hn : ¬ x.significand ≥ 2 ^ 24 := by omega
  simp [round32, ho, hd, he, roundShift_zero, hn]

theorem round32_value_exact {x : Number} (h : Fits32 x) :
    (round32 x).map value = some (value x) := by rw [round32_exact h]; rfl

end Tile.Binary
