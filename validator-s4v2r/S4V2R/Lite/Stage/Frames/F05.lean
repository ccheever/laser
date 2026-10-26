import S4V2R.Lite.Stage.Frames.F04

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame05 : FunctionFrame := compilation_frame% LaserFragment.fn_948 at (compilationFrame04.offset + compilationFrame04.bytes)

theorem compilationFrame05_plan : planFrame LaserFragment.fn_948 (compilationFrame04.offset + compilationFrame04.bytes) = compilationFrame05 := by
  snapshot_rfl

theorem compilationFrame05_valid : FrameCheck program compilationFrame05 := by
  decide +kernel

#print axioms compilationFrame05_plan
#print axioms compilationFrame05_valid
end S4V2R.Lite.Stage
