import S4V2R.Lite.Stage.Validation.F16
import S4V2R.Lite.Stage.Validation.Bounded

-- @ref LLP 0002.003#34-producers — check the frozen caller in bounded subtrees and retain every validation clause.
namespace S4V2R.Lite.Stage.Validation
open S4Shape.V2.Validation Bounded
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def rootFrame : Frame := static_frame% program, LaserFragment.fn_935

theorem root_frame : staticFrame program LaserFragment.fn_935 = .ok rootFrame := by snapshot_rfl
theorem root_head : functionHead program LaserFragment.fn_935 rootFrame = .ok () := by snapshot_rfl
theorem root_body : checkStmt program rootFrame 0 LaserFragment.fn_935.body = .ok () :=
  bounded_stmt% program, rootFrame, 0, LaserFragment.fn_935.body
theorem root_dag : checkDAG program (program.functions.length+1) [] LaserFragment.fn_935.name = .ok () := by
  snapshot_rfl

theorem checked17 : checkedFunction program LaserFragment.fn_935 = .ok () :=
  checked_of_parts program LaserFragment.fn_935 rootFrame root_frame root_head root_body root_dag

#print axioms checked17
end S4V2R.Lite.Stage.Validation
