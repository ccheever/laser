import S4V2R.Lite.Stage.Frames.F11

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame12 : FunctionFrame := compilation_frame% LaserFragment.fn_946 at (compilationFrame11.offset + compilationFrame11.bytes)

theorem compilationFrame12_plan : planFrame LaserFragment.fn_946 (compilationFrame11.offset + compilationFrame11.bytes) = compilationFrame12 := by
  snapshot_rfl

theorem compilationFrame12_valid : FrameCheck program compilationFrame12 := by
  decide +kernel

#print axioms compilationFrame12_plan
#print axioms compilationFrame12_valid
end S4V2R.Lite.Stage
