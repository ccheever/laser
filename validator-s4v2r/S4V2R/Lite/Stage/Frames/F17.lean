import S4V2R.Lite.Stage.Frames.F16

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame17 : FunctionFrame := compilation_frame% LaserFragment.fn_935 at (compilationFrame16.offset + compilationFrame16.bytes)

theorem compilationFrame17_plan : planFrame LaserFragment.fn_935 (compilationFrame16.offset + compilationFrame16.bytes) = compilationFrame17 := by
  snapshot_rfl

theorem compilationFrame17_valid : FrameCheck program compilationFrame17 := by
  decide +kernel

#print axioms compilationFrame17_plan
#print axioms compilationFrame17_valid
end S4V2R.Lite.Stage
