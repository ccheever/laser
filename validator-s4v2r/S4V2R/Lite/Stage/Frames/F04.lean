import S4V2R.Lite.Stage.Frames.F03

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame04 : FunctionFrame := compilation_frame% LaserFragment.fn_940 at (compilationFrame03.offset + compilationFrame03.bytes)

theorem compilationFrame04_plan : planFrame LaserFragment.fn_940 (compilationFrame03.offset + compilationFrame03.bytes) = compilationFrame04 := by
  snapshot_rfl

theorem compilationFrame04_valid : FrameCheck program compilationFrame04 := by
  decide +kernel

#print axioms compilationFrame04_plan
#print axioms compilationFrame04_valid
end S4V2R.Lite.Stage
