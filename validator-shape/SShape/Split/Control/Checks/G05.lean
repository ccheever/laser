import SShape.Split.Control.Checks.G04

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_35 : staticChunk 35 = true := by decide +kernel
theorem static_36 : staticChunk 36 = true := by decide +kernel
theorem static_37 : staticChunk 37 = true := by decide +kernel
theorem static_38 : staticChunk 38 = true := by decide +kernel
theorem static_39 : staticChunk 39 = true := by decide +kernel
theorem static_40 : staticChunk 40 = true := by decide +kernel
theorem static_41 : staticChunk 41 = true := by decide +kernel

end SShape.Split.Control
