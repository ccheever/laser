import S4V2R.Lite.Stage.Frames.F00

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame01 : FunctionFrame := compilation_frame% LaserFragment.fn_942 at (compilationFrame00.offset + compilationFrame00.bytes)

theorem compilationFrame01_plan : planFrame LaserFragment.fn_942 (compilationFrame00.offset + compilationFrame00.bytes) = compilationFrame01 := by
  snapshot_rfl

theorem compilationFrame01_valid : FrameCheck program compilationFrame01 := by
  decide +kernel

#print axioms compilationFrame01_plan
#print axioms compilationFrame01_valid
end S4V2R.Lite.Stage
