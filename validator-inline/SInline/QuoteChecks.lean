import SInline.Instances

-- @ref LLP 0002.003#34-producers — generator quotations are sealed by kernel equalities, including unchanged caller locals.
namespace SInline
open Validator Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem inline_scan_body : inlineScan.body = _root_.inlineBody S4Shape.V2.shapeProgram.functions S4Shape.V2.shapeScan.body := by snapshot_rfl

theorem inline_root_body : inlineRoot.body = _root_.inlineBody S4Shape.V2.shapeProgram.functions S4Shape.V2.shapeRoot.body := by snapshot_rfl

theorem scan_original_locals : inlineScan.locals.take S4Shape.V2.shapeScan.locals.length = S4Shape.V2.shapeScan.locals := by snapshot_rfl

theorem root_original_locals : inlineRoot.locals.take S4Shape.V2.shapeRoot.locals.length = S4Shape.V2.shapeRoot.locals := by snapshot_rfl

theorem scan_params : inlineScan.params = S4Shape.V2.shapeScan.params := rfl
theorem root_params : inlineRoot.params = S4Shape.V2.shapeRoot.params := rfl
theorem scan_results : inlineScan.results = S4Shape.V2.shapeScan.results := rfl
theorem root_results : inlineRoot.results = S4Shape.V2.shapeRoot.results := rfl

-- Generator provenance is a build check. The body and declaration facts above
-- carry the semantic and compiler proof, independently of this comparison.
#eval show IO Unit from do
  let pairs : List (String × Function × Function) := [("scan",inlineScan,S4Shape.V2.shapeScan),("root",inlineRoot,S4Shape.V2.shapeRoot)]
  for (label,literal,source) in pairs do
    let generated := _root_.inlineFn S4Shape.V2.shapeProgram.functions source
    unless Lean.toExpr literal == Lean.toExpr generated do
      throw (IO.userError s!"inline {label}: generator/literal constructor drift")
  IO.println "Inline quote provenance: both complete literal functions match the generator; body equalities are kernel checked separately."

#print axioms inline_scan_body
#print axioms inline_root_body
end SInline
