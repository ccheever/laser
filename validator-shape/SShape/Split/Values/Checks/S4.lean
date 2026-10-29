import SShape.Split.Values.SmallPins
-- @ref LLP 0002.003#34-producers — kernel-check operand and boundary facts in bounded chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem s_4 : smallChunk 4 = true := by decide +kernel
end SShape.Split.Values.Checks
