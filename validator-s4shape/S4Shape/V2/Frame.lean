import S4Shape.V2.EntryShape
import S4Shape.V2.IdentCode
import S4Shape.EmitCode

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — prove the smaller allocation fits the unchanged contractual frame.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 8000000

def frameBudget (fn : Function) : Nat :=
  align16 (8*fn.locals.length + 16*(fn.params.filterMap fun p => match p with
    | .buffer b => some b.name | _ => none).length + 8*fn.results.length + 520)

theorem plan_frame_bytes (fn : Function) (offset : Nat) : (planFrame fn offset).bytes = frameBudget fn := by
  simp [planFrame,frameBudget,List.length_zipIdx,Nat.add_assoc]
  rfl

theorem plan_frame_offset (fn : Function) (offset : Nat) : (planFrame fn offset).offset = offset := rfl

private theorem plan_frames_end (functions : List Function) (offset : Nat) :
    (planFrames offset functions).foldl (fun n f => max n (f.offset+f.bytes)) offset =
      offset + (functions.map frameBudget).sum := by
  induction functions generalizing offset with
  | nil => simp [planFrames]
  | cons fn rest ih =>
    simp only [planFrames,List.foldl_cons,plan_frame_bytes,plan_frame_offset]
    rw [Nat.max_eq_right (by omega)]
    rw [ih]
    simp [Nat.add_assoc]

theorem frame_bytes_plan (p : Program) : frameBytes (plan p) = 80 + (p.functions.map frameBudget).sum := by
  exact plan_frames_end p.functions 80

theorem frame_budget_mono (f v : Function) (locals : v.locals.length ≤ f.locals.length)
    (params : v.params = f.params) (results : v.results = f.results) : frameBudget v ≤ frameBudget f := by
  simp only [frameBudget,params,results,align16]
  omega

private theorem emit_budget : frameBudget shapeEmit ≤ frameBudget LaserFragment.fn_933 := by
  apply frame_budget_mono
  · rw [shapeEmit,EmitProof.flat_locals]
    simp only [EmitProof.flatLocals,List.length_take]
    omega
  · exact EmitProof.flat_params
  · rw [shapeEmit,S4Shape.shapeEmit,EmitProof.flat_raw,compact_results]

private theorem ident_budget : frameBudget shapeIdent ≤ frameBudget LaserFragment.fn_945 := by
  apply frame_budget_mono
  · rw [IdentProof.ident_locals]
    decide +kernel
  · exact IdentProof.ident_params
  · rw [shapeIdent,IdentProof.ident_raw,compact_results]
    rfl

private theorem scan_budget : frameBudget shapeScan ≤ frameBudget LaserFragment.fn_934 := by
  apply frame_budget_mono
  · exact ((scan_locals_sublist _).trans (scan_locals_sublist _)).length_le
  · simp only [shapeScan,S4Shape.shapeScan,scan_params]
  · simp only [shapeScan,S4Shape.shapeScan,scan_results]

private theorem root_budget : frameBudget shapeRoot ≤ frameBudget LaserFragment.fn_935 := by
  apply frame_budget_mono
  · exact ((scan_locals_sublist _).trans (scan_locals_sublist _)).length_le
  · simp only [shapeRoot,S4Shape.shapeRoot,scan_params]
  · simp only [shapeRoot,S4Shape.shapeRoot,scan_results]

/-- This avoids evaluating the optimizer: local filtering is enough to bound
both whole-caller cleanup frames by the corresponding frozen frames. -/
theorem allocation_fits : frameBytes shapeAllocation ≤ 25904 := by
  have frozen : 80 + (lexerS3.functions.map frameBudget).sum = 25904 := by
    rw [← frame_bytes_plan,lexerAllocation_plan,lexer_frameBytes]
  have functions : lexerS3.functions = [
    LaserFragment.fn_950,LaserFragment.fn_942,LaserFragment.fn_944,
    LaserFragment.fn_939,LaserFragment.fn_940,LaserFragment.fn_948,
    LaserFragment.fn_933,LaserFragment.fn_943,LaserFragment.fn_945,LaserFragment.fn_949,
    LaserFragment.fn_937,LaserFragment.fn_938,LaserFragment.fn_946,
    LaserFragment.fn_947,LaserFragment.fn_941,LaserFragment.fn_951,
    LaserFragment.fn_934,LaserFragment.fn_935] := rfl
  have e := emit_budget
  have i := ident_budget
  have s := scan_budget
  have r := root_budget
  change frameBytes (plan shapeProgram) ≤ _
  rw [frame_bytes_plan,functions_exact]
  simp only [functions,List.map_cons,List.map_nil,List.sum_cons,List.sum_nil] at frozen ⊢
  omega

theorem contractual_frame_fits : frameBytes shapeAllocation ≤ shapeProgram.entry.frameBytes := by
  rw [contractual_frame_bytes]
  exact allocation_fits

#print axioms allocation_fits
#print axioms contractual_frame_fits
end S4Shape.V2
