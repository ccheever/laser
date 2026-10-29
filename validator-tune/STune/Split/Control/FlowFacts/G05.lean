import STune.Split.Control.FlowFacts.G04

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_40 : flowChunk 40 = true := by decide +kernel
theorem flow_41 : flowChunk 41 = true := by decide +kernel
theorem flow_42 : flowChunk 42 = true := by decide +kernel
theorem flow_43 : flowChunk 43 = true := by decide +kernel
theorem flow_44 : flowChunk 44 = true := by decide +kernel
theorem flow_45 : flowChunk 45 = true := by decide +kernel
theorem flow_46 : flowChunk 46 = true := by decide +kernel
theorem flow_47 : flowChunk 47 = true := by decide +kernel

end STune.Split.Control
