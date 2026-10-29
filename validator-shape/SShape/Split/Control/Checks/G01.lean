import SShape.Split.Control.Checks.G00

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_7 : staticChunk 7 = true := by decide +kernel
theorem static_8 : staticChunk 8 = true := by decide +kernel
theorem static_9 : staticChunk 9 = true := by decide +kernel
theorem static_10 : staticChunk 10 = true := by decide +kernel
theorem static_11 : staticChunk 11 = true := by decide +kernel
theorem static_12 : staticChunk 12 = true := by decide +kernel
theorem static_13 : staticChunk 13 = true := by decide +kernel

end SShape.Split.Control
