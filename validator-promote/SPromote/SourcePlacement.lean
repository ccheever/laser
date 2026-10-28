import SPromote.SourceLookup
import SPromote.PureSound

/-!
[inferred] Reuse the proved inline compilation boundary for instruction
membership, fetch and reserved-state laws. The new layer does not reprove or
replace the source image's compiler theorem.
-- @ref LLP 0002.003#118-s4-the-route — reuse the existing inline machine placement and ABI surface.
-/
namespace SPromote.SourcePlacement
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem placement : ImagePlacement SInline.inlineProgram SInline.inlineRecipeImage :=
  ((S4Homes.placementSound S4Homes.atomicWide).1 _ _ _ SInline.recipe_compiles).2.2.2

theorem instruction_count : SInline.inlineRecipeImage.intentions.length = 8967 := by
  rw [←InstanceCheck.source_code_eq,Array.length_toList,InstanceCheck.source_code_size]

theorem member (index : Nat) (bound : index < 8967) :
    Context.sourceInstruction index ∈ SInline.inlineRecipeImage.intentions := by
  have inside : index < SInline.inlineRecipeImage.intentions.length := by rw [instruction_count]; exact bound
  have lookup := SourceLookup.instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at lookup
  rw [lookup]
  exact List.getElem_mem inside

theorem reserved (index : Nat) (bound : index < 8967) : ReservedInstruction (Context.sourceInstruction index) :=
  placement.2.2.2.2.2.2.2.2.2.2.1 _ (member index bound)

theorem last_not_pure : PureSound.supported (Context.sourceInstruction 8966) = false := by decide +kernel

#print axioms reserved
end SPromote.SourcePlacement
