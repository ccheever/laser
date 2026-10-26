import S4V2R.Lite.Stage.Frames.F09

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame10 : FunctionFrame := compilation_frame% LaserFragment.fn_937 at (compilationFrame09.offset + compilationFrame09.bytes)

theorem compilationFrame10_plan : planFrame LaserFragment.fn_937 (compilationFrame09.offset + compilationFrame09.bytes) = compilationFrame10 := by
  snapshot_rfl

theorem compilationFrame10_valid : FrameCheck program compilationFrame10 := by
  decide +kernel

#print axioms compilationFrame10_plan
#print axioms compilationFrame10_valid
end S4V2R.Lite.Stage
