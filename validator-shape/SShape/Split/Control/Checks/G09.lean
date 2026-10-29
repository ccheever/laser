import SShape.Split.Control.Checks.G08

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_63 : staticChunk 63 = true := by decide +kernel
theorem static_64 : staticChunk 64 = true := by decide +kernel
theorem static_65 : staticChunk 65 = true := by decide +kernel
theorem static_66 : staticChunk 66 = true := by decide +kernel
theorem static_67 : staticChunk 67 = true := by decide +kernel
theorem static_68 : staticChunk 68 = true := by decide +kernel
theorem static_69 : staticChunk 69 = true := by decide +kernel

end SShape.Split.Control
