import SShape.Split.Control.Checks.G02

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_21 : staticChunk 21 = true := by decide +kernel
theorem static_22 : staticChunk 22 = true := by decide +kernel
theorem static_23 : staticChunk 23 = true := by decide +kernel
theorem static_24 : staticChunk 24 = true := by decide +kernel
theorem static_25 : staticChunk 25 = true := by decide +kernel
theorem static_26 : staticChunk 26 = true := by decide +kernel
theorem static_27 : staticChunk 27 = true := by decide +kernel

end SShape.Split.Control
