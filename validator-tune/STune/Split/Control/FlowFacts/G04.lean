import STune.Split.Control.FlowFacts.G03

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_32 : flowChunk 32 = true := by decide +kernel
theorem flow_33 : flowChunk 33 = true := by decide +kernel
theorem flow_34 : flowChunk 34 = true := by decide +kernel
theorem flow_35 : flowChunk 35 = true := by decide +kernel
theorem flow_36 : flowChunk 36 = true := by decide +kernel
theorem flow_37 : flowChunk 37 = true := by decide +kernel
theorem flow_38 : flowChunk 38 = true := by decide +kernel
theorem flow_39 : flowChunk 39 = true := by decide +kernel

end STune.Split.Control
