import S4V2R.Lite.Stage.Validation.F15
import S4V2R.Lite.Stage.Validation.Bounded

-- @ref LLP 0002.003#34-producers — check the frozen caller in bounded subtrees and retain every validation clause.
namespace S4V2R.Lite.Stage.Validation
open S4Shape.V2.Validation Bounded
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def scanFrame : Frame := static_frame% program, LaserFragment.fn_934

theorem scan_frame : staticFrame program LaserFragment.fn_934 = .ok scanFrame := by snapshot_rfl
theorem scan_head : functionHead program LaserFragment.fn_934 scanFrame = .ok () := by snapshot_rfl
theorem scan_body : checkStmt program scanFrame 0 LaserFragment.fn_934.body = .ok () :=
  bounded_stmt% program, scanFrame, 0, LaserFragment.fn_934.body
theorem scan_dag : checkDAG program (program.functions.length+1) [] LaserFragment.fn_934.name = .ok () := by
  snapshot_rfl

theorem checked16 : checkedFunction program LaserFragment.fn_934 = .ok () :=
  checked_of_parts program LaserFragment.fn_934 scanFrame scan_frame scan_head scan_body scan_dag

#print axioms checked16
end S4V2R.Lite.Stage.Validation
