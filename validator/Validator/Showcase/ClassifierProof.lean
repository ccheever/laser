import Validator.Showcase.LaneLemmas
import Validator.Showcase.IdentStep
import Validator.Showcase.FragmentLemmas

/-!
[inferred] Step-specific classifier obligations. Exhaustive kernel decision proofs
cover only small byte identities; packing and CTZ use the reusable layer.
-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — 16-byte classification.
-/
namespace Validator.Showcase
namespace IdentStep

def alphaVec (v : V128) : V128 :=
  vgt (v ||| splat 32) (splat 96) &&& vgt (splat 123) (v ||| splat 32)
def spacesVec (v : V128) : V128 := veq v (splat 32) ||| veq v (splat 9)
def identVec (v next : V128) : V128 :=
  ((alphaVec v ||| (vgt v (splat 47) &&& vgt (splat 58) v)) ||| veq v (splat 95)) |||
    (veq v (splat 45) &&& alphaVec next)

set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

/-- [inferred] Exhaustive 256-byte proofs, reduced by the kernel. -/
theorem alpha_byte : ∀ b : Byte,
    (decide (96#8 < (b ||| 32)) && decide ((b ||| 32) < 123#8)) = Spec.letter b := by decide

theorem digits_byte : ∀ b : Byte,
    (decide (47#8 < b) && decide (b < 58#8)) =
      (decide (48#8 ≤ b) && decide (b ≤ 57#8)) := by decide

theorem starts_byte : ∀ b : Byte,
    (b == 95 || ((b.setWidth 64 ||| 32) - 97 ≤ 25#64)) = Spec.first b := by decide

theorem starts_value : ∀ b : Byte,
    (if b.setWidth 64 = 95#64 then 1#64 else
      if (b.setWidth 64 ||| 32) - 97 ≤ 25#64 then 1#64 else 0#64) =
      (if Spec.first b then 1#64 else 0#64) := by decide

theorem alpha_lanes (v : V128) (i : Nat) (hi : i < 16) :
    lane (alphaVec v) i = truthByte (Spec.letter (lane v i)) := by
  simp only [alphaVec, lane_and, vgt, lane_zip _ _ _ _ hi, lane_or, lane_splat _ _ hi, truth_and]
  exact congrArg truthByte (alpha_byte (lane v i))

theorem spaces_lanes (v : V128) (i : Nat) (hi : i < 16) :
    lane (spacesVec v) i = truthByte (Spec.space (lane v i)) := by
  simp [spacesVec, veq, hi, Spec.space]

theorem ident_lanes (v next : V128) (i : Nat) (hi : i < 16) :
    lane (identVec v next) i = truthByte (Spec.continues (lane v i) (lane next i)) := by
  simp only [identVec, lane_or, lane_and, alpha_lanes _ _ hi, veq, vgt,
    lane_zip _ _ _ _ hi, lane_splat _ _ hi, truth_or, truth_and]
  unfold Spec.continues
  exact congrArg (fun b => truthByte ((Spec.letter (lane v i) || b) ||
    lane v i == 95 || (lane v i == 45 && Spec.letter (lane next i)))) (digits_byte (lane v i))

end IdentStep
end Validator.Showcase
