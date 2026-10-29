import SShape.Run

/-! [inferred] Quote only the small instruction regions used by local replay.
The following pin theorems recheck each instruction against the frozen image;
quotation is solely a proposal and avoids unfolding the complete images in
symbolic machine calculations.
-- @ref LLP 0002.003#34-producers — bound kernel replay data by actual macro regions.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := shapeSourceCode) "shape_source_code%" num num : term
syntax (name := shapeTargetCode) "shape_target_code%" num num : term

open Meta Elab Term in
@[term_elab shapeSourceCode] unsafe def elabShapeSourceCode : TermElab := fun stx _ => do
  let first := (stx[1].isNatLit?.getD 0)
  let count := (stx[2].isNatLit?.getD 0)
  let mut code : Array Arm64.Instr := #[]
  for index in [first:first+count] do
    let instruction ← evalExpr Arm64.Instr (mkConst ``Arm64.Instr)
      (mkApp (mkConst ``Certificate.source) (toExpr index))
    code := code.push instruction
  return toExpr code

open Meta Elab Term in
@[term_elab shapeTargetCode] unsafe def elabShapeTargetCode : TermElab := fun stx _ => do
  let first := (stx[1].isNatLit?.getD 0)
  let count := (stx[2].isNatLit?.getD 0)
  let mut code : Array Arm64.Instr := #[]
  for index in [first:first+count] do
    let instruction ← evalExpr Arm64.Instr (mkConst ``Arm64.Instr)
      (mkApp (mkConst ``Certificate.target) (toExpr index))
    code := code.push instruction
  return toExpr code

def pureSource0 : Array Arm64.Instr := shape_source_code% 3362 14
def pureTarget0 : Array Arm64.Instr := shape_target_code% 3343 7
def pureSource1 : Array Arm64.Instr := shape_source_code% 3390 23
def pureTarget1 : Array Arm64.Instr := shape_target_code% 3364 11
def pureSource2 : Array Arm64.Instr := shape_source_code% 1844 23
def pureTarget2 : Array Arm64.Instr := shape_target_code% 1837 11
def pureSource3 : Array Arm64.Instr := shape_source_code% 3934 33
def pureTarget3 : Array Arm64.Instr := shape_target_code% 3896 11
def newlineSource : Array Arm64.Instr := shape_source_code% 76 15
def newlineTarget : Array Arm64.Instr := shape_target_code% 76 8

theorem pureSource0_pin : pureSource0.toList = (List.range 14).map (fun j => Certificate.source (3362+j)) := by decide +kernel
theorem pureTarget0_pin : pureTarget0.toList = (List.range 7).map (fun j => Certificate.target (3343+j)) := by decide +kernel
theorem pureSource1_pin : pureSource1.toList = (List.range 23).map (fun j => Certificate.source (3390+j)) := by decide +kernel
theorem pureTarget1_pin : pureTarget1.toList = (List.range 11).map (fun j => Certificate.target (3364+j)) := by decide +kernel
theorem pureSource2_pin : pureSource2.toList = (List.range 23).map (fun j => Certificate.source (1844+j)) := by decide +kernel
theorem pureTarget2_pin : pureTarget2.toList = (List.range 11).map (fun j => Certificate.target (1837+j)) := by decide +kernel
theorem pureSource3_pin : pureSource3.toList = (List.range 33).map (fun j => Certificate.source (3934+j)) := by decide +kernel
theorem pureTarget3_pin : pureTarget3.toList = (List.range 11).map (fun j => Certificate.target (3896+j)) := by decide +kernel
theorem newlineSource_pin : newlineSource.toList = (List.range 15).map (fun j => Certificate.source (76+j)) := by decide +kernel
theorem newlineTarget_pin : newlineTarget.toList = (List.range 8).map (fun j => Certificate.target (76+j)) := by decide +kernel

end SShape.Split.Control
