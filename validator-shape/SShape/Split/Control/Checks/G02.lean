import SShape.Split.Control.Checks.G01

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_14 : staticChunk 14 = true := by decide +kernel
theorem static_15 : staticChunk 15 = true := by decide +kernel
theorem static_16 : staticChunk 16 = true := by decide +kernel
theorem static_17 : staticChunk 17 = true := by decide +kernel
theorem static_18 : staticChunk 18 = true := by decide +kernel
theorem static_19 : staticChunk 19 = true := by decide +kernel
theorem static_20 : staticChunk 20 = true := by decide +kernel

end SShape.Split.Control
