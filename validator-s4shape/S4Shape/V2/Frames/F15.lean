import S4Shape.V2.Frames.F14

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame15 : FunctionFrame := compilation_frame% LaserFragment.fn_951 at (compilationFrame14.offset + compilationFrame14.bytes)

theorem compilationFrame15_plan : planFrame LaserFragment.fn_951 (compilationFrame14.offset + compilationFrame14.bytes) = compilationFrame15 := by
  snapshot_rfl

theorem compilationFrame15_valid : FrameCheck compilationProgram compilationFrame15 := by
  decide +kernel

#print axioms compilationFrame15_plan
#print axioms compilationFrame15_valid
end S4Shape.V2
