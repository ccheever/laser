import S4V2R.Lite.Stage.Frames.F13

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame14 : FunctionFrame := compilation_frame% LaserFragment.fn_941 at (compilationFrame13.offset + compilationFrame13.bytes)

theorem compilationFrame14_plan : planFrame LaserFragment.fn_941 (compilationFrame13.offset + compilationFrame13.bytes) = compilationFrame14 := by
  snapshot_rfl

theorem compilationFrame14_valid : FrameCheck program compilationFrame14 := by
  decide +kernel

#print axioms compilationFrame14_plan
#print axioms compilationFrame14_valid
end S4V2R.Lite.Stage
