import STune.Split.Control.FlowFacts.G01

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_16 : flowChunk 16 = true := by decide +kernel
theorem flow_17 : flowChunk 17 = true := by decide +kernel
theorem flow_18 : flowChunk 18 = true := by decide +kernel
theorem flow_19 : flowChunk 19 = true := by decide +kernel
theorem flow_20 : flowChunk 20 = true := by decide +kernel
theorem flow_21 : flowChunk 21 = true := by decide +kernel
theorem flow_22 : flowChunk 22 = true := by decide +kernel
theorem flow_23 : flowChunk 23 = true := by decide +kernel

end STune.Split.Control
