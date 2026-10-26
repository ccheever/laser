import S4V2R.Lite.Stage.Frames.F05

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame06 : FunctionFrame := compilation_frame% S4Shape.V2.compilationEmit at (compilationFrame05.offset + compilationFrame05.bytes)

theorem compilationFrame06_plan : planFrame S4Shape.V2.compilationEmit (compilationFrame05.offset + compilationFrame05.bytes) = compilationFrame06 := by
  snapshot_rfl

theorem compilationFrame06_valid : FrameCheck program compilationFrame06 := by
  decide +kernel

#print axioms compilationFrame06_plan
#print axioms compilationFrame06_valid
end S4V2R.Lite.Stage
