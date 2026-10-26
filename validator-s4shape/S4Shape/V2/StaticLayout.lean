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

private theorem scan_no_lanes (fn : Function)
    (h : fn.locals.any (fun d => d.ty == .lane128) = false) :
    (Rewrite.scanLocals fn).locals.any (fun d => d.ty == .lane128) = false := by
  simp only [List.any_eq_false] at h ⊢
  intro d member
  exact h d (scan_locals_sublist fn |>.subset member)

theorem shape_no_lanes : shapeProgram.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false := by
  have emit : shapeEmit.locals.any (fun d => d.ty == .lane128) = false := by
    rw [shapeEmit,EmitProof.flat_locals]
    decide +kernel
  have ident : shapeIdent.locals.any (fun d => d.ty == .lane128) = false := by
    rw [IdentProof.ident_locals]
    decide +kernel
  have scan : shapeScan.locals.any (fun d => d.ty == .lane128) = false := by
    apply scan_no_lanes
    apply scan_no_lanes
    decide +kernel
  have root : shapeRoot.locals.any (fun d => d.ty == .lane128) = false := by
    apply scan_no_lanes
    apply scan_no_lanes
    decide +kernel
  rw [functions_exact]
  simp only [List.any_cons,List.any_nil,emit,ident,scan,root,Bool.false_or,Bool.or_false]
  decide +kernel

#print axioms shape_layout_resolved
#print axioms shape_no_lanes
end S4Shape.V2
