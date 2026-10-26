import S4V2R.Lite.Stage.Frames.F08

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame09 : FunctionFrame := compilation_frame% LaserFragment.fn_949 at (compilationFrame08.offset + compilationFrame08.bytes)

theorem compilationFrame09_plan : planFrame LaserFragment.fn_949 (compilationFrame08.offset + compilationFrame08.bytes) = compilationFrame09 := by
  snapshot_rfl

theorem compilationFrame09_valid : FrameCheck program compilationFrame09 := by
  decide +kernel

#print axioms compilationFrame09_plan
#print axioms compilationFrame09_valid
end S4V2R.Lite.Stage
