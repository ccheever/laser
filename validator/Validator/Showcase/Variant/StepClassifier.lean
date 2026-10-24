import Validator.Showcase.Variant.LayerOps
import Validator.Showcase.Variant.IdentStep2
import Validator.Showcase.BodyProof

/-!
[inferred] Variant-specific table obligations; each byte identity is checked by
kernel reduction over all 256 bytes. No native evaluator is used in proofs.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — table-based re-proof cost.
-/
namespace Validator.Showcase.IdentStep2

def bits (b : Byte) : Byte := nibbleByte lowTable highTable b
theorem bits_eq (b : Byte) : nibbleByte lowTable highTable b = bits b := rfl
def classVec (v : V128) : V128 := nibbleClass lowTable highTable v

def spacesVec (v : V128) : V128 := masked (classVec v) 96
def identVec (v next : V128) : V128 :=
  masked (classVec v) 15 ||| (masked (classVec v) 16 &&& masked (classVec next) 3)

set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem letter_byte : ∀ b : Byte, (!(bits b &&& 3 == 0)) = Spec.letter b := by decide
theorem base_byte : ∀ b : Byte, (!(bits b &&& 15 == 0)) =
    (Spec.letter b || (48 ≤ b && b ≤ 57) || b == 95) := by decide
theorem hyphen_byte : ∀ b : Byte, (!(bits b &&& 16 == 0)) = (b == 45) := by decide
theorem first_value : ∀ b : Byte,
    (if (bits b &&& 11).setWidth 64 = 0#64 then 0#64 else 1#64) =
      (if Spec.first b then 1#64 else 0#64) := by decide
theorem spaces_byte : ∀ b : Byte, (!(bits b &&& 96 == 0)) = Spec.space b := by decide

theorem spaces_lanes (v : V128) (i : Nat) (hi : i < 16) :
    lane (spacesVec v) i = truthByte (Spec.space (lane v i)) := by
  simp only [spacesVec, lane_masked _ _ _ hi, classVec, lane_nibbleClass _ _ _ _ hi]
  exact congrArg truthByte (spaces_byte _)

theorem ident_lanes (v next : V128) (i : Nat) (hi : i < 16) :
    lane (identVec v next) i = truthByte (Spec.continues (lane v i) (lane next i)) := by
  simp only [identVec, lane_or, lane_and, lane_masked _ _ _ hi,
    classVec, lane_nibbleClass _ _ _ _ hi, bits_eq, base_byte, hyphen_byte,
    letter_byte, truth_and, truth_or, Spec.continues]

end Validator.Showcase.IdentStep2
