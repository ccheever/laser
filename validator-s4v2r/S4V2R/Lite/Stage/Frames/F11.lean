import S4V2R.Lite.Stage.Frames.F10

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame11 : FunctionFrame := compilation_frame% LaserFragment.fn_938 at (compilationFrame10.offset + compilationFrame10.bytes)

theorem compilationFrame11_plan : planFrame LaserFragment.fn_938 (compilationFrame10.offset + compilationFrame10.bytes) = compilationFrame11 := by
  snapshot_rfl

theorem compilationFrame11_valid : FrameCheck program compilationFrame11 := by
  decide +kernel

#print axioms compilationFrame11_plan
#print axioms compilationFrame11_valid
end S4V2R.Lite.Stage
