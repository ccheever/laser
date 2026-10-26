import S4V2R.Lite.Stage.Frames.F06

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame07 : FunctionFrame := compilation_frame% LaserFragment.fn_943 at (compilationFrame06.offset + compilationFrame06.bytes)

theorem compilationFrame07_plan : planFrame LaserFragment.fn_943 (compilationFrame06.offset + compilationFrame06.bytes) = compilationFrame07 := by
  snapshot_rfl

theorem compilationFrame07_valid : FrameCheck program compilationFrame07 := by
  decide +kernel

#print axioms compilationFrame07_plan
#print axioms compilationFrame07_valid
end S4V2R.Lite.Stage
