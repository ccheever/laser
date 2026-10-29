import STune.Split.Control.FlowFacts.G02

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_24 : flowChunk 24 = true := by decide +kernel
theorem flow_25 : flowChunk 25 = true := by decide +kernel
theorem flow_26 : flowChunk 26 = true := by decide +kernel
theorem flow_27 : flowChunk 27 = true := by decide +kernel
theorem flow_28 : flowChunk 28 = true := by decide +kernel
theorem flow_29 : flowChunk 29 = true := by decide +kernel
theorem flow_30 : flowChunk 30 = true := by decide +kernel
theorem flow_31 : flowChunk 31 = true := by decide +kernel

end STune.Split.Control
