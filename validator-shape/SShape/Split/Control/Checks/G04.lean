import SShape.Split.Control.Checks.G03

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_28 : staticChunk 28 = true := by decide +kernel
theorem static_29 : staticChunk 29 = true := by decide +kernel
theorem static_30 : staticChunk 30 = true := by decide +kernel
theorem static_31 : staticChunk 31 = true := by decide +kernel
theorem static_32 : staticChunk 32 = true := by decide +kernel
theorem static_33 : staticChunk 33 = true := by decide +kernel
theorem static_34 : staticChunk 34 = true := by decide +kernel

end SShape.Split.Control
