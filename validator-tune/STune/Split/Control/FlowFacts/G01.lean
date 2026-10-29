import STune.Split.Control.FlowFacts.G00

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_8 : flowChunk 8 = true := by decide +kernel
theorem flow_9 : flowChunk 9 = true := by decide +kernel
theorem flow_10 : flowChunk 10 = true := by decide +kernel
theorem flow_11 : flowChunk 11 = true := by decide +kernel
theorem flow_12 : flowChunk 12 = true := by decide +kernel
theorem flow_13 : flowChunk 13 = true := by decide +kernel
theorem flow_14 : flowChunk 14 = true := by decide +kernel
theorem flow_15 : flowChunk 15 = true := by decide +kernel

end STune.Split.Control
