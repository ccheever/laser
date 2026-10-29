import SShape.Split.Control.Checks.G07

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_56 : staticChunk 56 = true := by decide +kernel
theorem static_57 : staticChunk 57 = true := by decide +kernel
theorem static_58 : staticChunk 58 = true := by decide +kernel
theorem static_59 : staticChunk 59 = true := by decide +kernel
theorem static_60 : staticChunk 60 = true := by decide +kernel
theorem static_61 : staticChunk 61 = true := by decide +kernel
theorem static_62 : staticChunk 62 = true := by decide +kernel

end SShape.Split.Control
