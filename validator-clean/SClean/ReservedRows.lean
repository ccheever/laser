import SClean.TargetLookup
import SClean.ImagePlacement
import SPromote.TargetLookup

/-!
[inferred] Both literal instruction lookups inherit the complete image's
semantic reserved-register contract. In particular every actual row retains
SP and the frame base; no producer claim about register writes is needed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect typed cleanup rows to the actual placed-image reserved-register proof.
-/
namespace SClean.ReservedRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.Target.bundle bundle

theorem source (index : Nat) (bound : index < 8985) : ReservedInstruction (Position.source index) := by
  have inside : index < SPromote.promotedImage.intentions.length := by rw [SPromote.DecodeFacts.instruction_count]; exact bound
  have actual := SPromote.TargetLookup.instruction index bound
  change Position.source index = SPromote.promotedImage.intentions[index]?.getD (.branch false 0) at actual
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [actual]
  exact SPromote.promoted_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem inside)

theorem target (index : Nat) (bound : index < 6027) : ReservedInstruction (Position.target index) := by
  have inside : index < cleanImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have actual := TargetLookup.instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [actual]
  exact clean_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem inside)

#print axioms source
#print axioms target
end SClean.ReservedRows
