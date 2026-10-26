import S4Shape.V2.Frames.F15

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame16 : FunctionFrame := compilation_frame% compilationScan at (compilationFrame15.offset + compilationFrame15.bytes)

theorem compilationFrame16_plan : planFrame compilationScan (compilationFrame15.offset + compilationFrame15.bytes) = compilationFrame16 := by
  snapshot_rfl

theorem compilationFrame16_valid : FrameCheck compilationProgram compilationFrame16 := by
  decide +kernel

#print axioms compilationFrame16_plan
#print axioms compilationFrame16_valid
end S4Shape.V2
