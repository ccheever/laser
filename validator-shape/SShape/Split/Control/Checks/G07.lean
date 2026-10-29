import SShape.Split.Control.Checks.G06

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_49 : staticChunk 49 = true := by decide +kernel
theorem static_50 : staticChunk 50 = true := by decide +kernel
theorem static_51 : staticChunk 51 = true := by decide +kernel
theorem static_52 : staticChunk 52 = true := by decide +kernel
theorem static_53 : staticChunk 53 = true := by decide +kernel
theorem static_54 : staticChunk 54 = true := by decide +kernel
theorem static_55 : staticChunk 55 = true := by decide +kernel

end SShape.Split.Control
