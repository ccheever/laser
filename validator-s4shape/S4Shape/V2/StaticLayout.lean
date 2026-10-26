import S4Shape.V2.Placement
import S4Shape.V2.EntryShape
import S4Shape.V2.IdentCode
import Validator.Lower.FragmentV1Alloc.LayoutProof

-- @ref LLP 0002.003#34-producers — finish layout from bounded encoder proofs and expose the exact remaining resolution row.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolved : Resolved := ⟨shapeImage.intentions,shapeImage.nodes,shapeImage.calls⟩
def shapePools : Encode.Pools := ⟨shapeImage.poolOffsets,thresholdBytes⟩

theorem shape_pools : Encode.placePools shapeProgram.constants (4*13750) = .ok shapePools := by
  rw [constants_eq]
  snapshot_rfl

theorem image_intentions_length : shapeImage.intentions.length = 13750 := rfl

theorem shape_layout_resolved : layoutResolved shapeProgram shapeAllocation shapeResolved = .ok shapeImage := by
  rw [layoutResolved_as_request]
  have instructions_eq : shapeResolved.instructions = shapeImage.intentions := rfl
  rw [instructions_eq]
  generalize hi : shapeImage.intentions = instructions
  have length : instructions.length = 13750 := by rw [← hi]; exact image_intentions_length
  have encoded : encodeInstructions instructions = .ok shapeCodeWords := by rw [← hi]; exact shape_encoded
  have bound : 0+4*instructions.length ≤ 2^32 := by rw [length]; decide
  rw [Encode.layoutRaw,firstPass_entry,firstPass_instructions _ _ _ bound]
  simp only [Nat.zero_add,Bind.bind,Except.bind]
  rw [length,shape_pools]
  simp only [Bind.bind,Except.bind,secondPass_entry,secondPass_instructions,encoded]
  rw [← hi]
  simp only [entry_eq]
  rfl

theorem shape_no_lanes : shapeProgram.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false := by
  decide +kernel

#print axioms shape_layout_resolved
#print axioms shape_no_lanes
end S4Shape.V2
