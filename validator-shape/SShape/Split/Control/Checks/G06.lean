import SShape.Split.Control.Checks.G05

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_42 : staticChunk 42 = true := by decide +kernel
theorem static_43 : staticChunk 43 = true := by decide +kernel
theorem static_44 : staticChunk 44 = true := by decide +kernel
theorem static_45 : staticChunk 45 = true := by decide +kernel
theorem static_46 : staticChunk 46 = true := by decide +kernel
theorem static_47 : staticChunk 47 = true := by decide +kernel
theorem static_48 : staticChunk 48 = true := by decide +kernel

end SShape.Split.Control
