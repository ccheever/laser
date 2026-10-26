import S4V2R.Lite.Stage.Program
import S4Shape.V2.AllocationSnapshots

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame00 : FunctionFrame := compilation_frame% LaserFragment.fn_950 at 80

theorem compilationFrame00_plan : planFrame LaserFragment.fn_950 80 = compilationFrame00 := by
  snapshot_rfl

theorem compilationFrame00_valid : FrameCheck program compilationFrame00 := by
  decide +kernel

#print axioms compilationFrame00_plan
#print axioms compilationFrame00_valid
end S4V2R.Lite.Stage
