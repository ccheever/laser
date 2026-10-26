import S4V2R.Lite.Stage.Frames.F01

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check each frame separately.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationFrame02 : FunctionFrame := compilation_frame% LaserFragment.fn_944 at (compilationFrame01.offset + compilationFrame01.bytes)

theorem compilationFrame02_plan : planFrame LaserFragment.fn_944 (compilationFrame01.offset + compilationFrame01.bytes) = compilationFrame02 := by
  snapshot_rfl

theorem compilationFrame02_valid : FrameCheck program compilationFrame02 := by
  decide +kernel

#print axioms compilationFrame02_plan
#print axioms compilationFrame02_valid
end S4V2R.Lite.Stage
