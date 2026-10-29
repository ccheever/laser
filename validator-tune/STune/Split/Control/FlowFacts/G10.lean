import STune.Split.Control.FlowFacts.G09

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_80 : flowChunk 80 = true := by decide +kernel
theorem flow_81 : flowChunk 81 = true := by decide +kernel
theorem flow_82 : flowChunk 82 = true := by decide +kernel
theorem flow_83 : flowChunk 83 = true := by decide +kernel
theorem flow_84 : flowChunk 84 = true := by decide +kernel
theorem flow_85 : flowChunk 85 = true := by decide +kernel
theorem flow_86 : flowChunk 86 = true := by decide +kernel
theorem flow_87 : flowChunk 87 = true := by decide +kernel

end STune.Split.Control
