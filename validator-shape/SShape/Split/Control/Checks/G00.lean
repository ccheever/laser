import SShape.Split.Control.Static

-- @ref LLP 0002.003#34-producers — kernel-check bounded control-demand chunks.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem static_0 : staticChunk 0 = true := by decide +kernel
theorem static_1 : staticChunk 1 = true := by decide +kernel
theorem static_2 : staticChunk 2 = true := by decide +kernel
theorem static_3 : staticChunk 3 = true := by decide +kernel
theorem static_4 : staticChunk 4 = true := by decide +kernel
theorem static_5 : staticChunk 5 = true := by decide +kernel
theorem static_6 : staticChunk 6 = true := by decide +kernel

end SShape.Split.Control
