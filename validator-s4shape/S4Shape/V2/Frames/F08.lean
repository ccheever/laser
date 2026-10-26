import S4Shape.V2.Frames.F07

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame08 : FunctionFrame := compilation_frame% compilationIdent at (compilationFrame07.offset + compilationFrame07.bytes)

theorem compilationFrame08_plan : planFrame compilationIdent (compilationFrame07.offset + compilationFrame07.bytes) = compilationFrame08 := by
  snapshot_rfl

theorem compilationFrame08_valid : FrameCheck compilationProgram compilationFrame08 := by
  decide +kernel

#print axioms compilationFrame08_plan
#print axioms compilationFrame08_valid
end S4Shape.V2
