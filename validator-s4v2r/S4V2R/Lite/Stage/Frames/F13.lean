import S4V2R.Lite.Stage.Frames.F12

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame13 : FunctionFrame := compilation_frame% LaserFragment.fn_947 at (compilationFrame12.offset + compilationFrame12.bytes)

theorem compilationFrame13_plan : planFrame LaserFragment.fn_947 (compilationFrame12.offset + compilationFrame12.bytes) = compilationFrame13 := by
  snapshot_rfl

theorem compilationFrame13_valid : FrameCheck program compilationFrame13 := by
  decide +kernel

#print axioms compilationFrame13_plan
#print axioms compilationFrame13_valid
end S4V2R.Lite.Stage
