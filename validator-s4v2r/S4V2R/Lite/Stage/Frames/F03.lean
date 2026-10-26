import S4V2R.Lite.Stage.Frames.F02

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame03 : FunctionFrame := compilation_frame% LaserFragment.fn_939 at (compilationFrame02.offset + compilationFrame02.bytes)

theorem compilationFrame03_plan : planFrame LaserFragment.fn_939 (compilationFrame02.offset + compilationFrame02.bytes) = compilationFrame03 := by
  snapshot_rfl

theorem compilationFrame03_valid : FrameCheck program compilationFrame03 := by
  decide +kernel

#print axioms compilationFrame03_plan
#print axioms compilationFrame03_valid
end S4V2R.Lite.Stage
