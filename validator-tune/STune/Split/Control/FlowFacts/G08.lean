import STune.Split.Control.FlowFacts.G07

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_64 : flowChunk 64 = true := by decide +kernel
theorem flow_65 : flowChunk 65 = true := by decide +kernel
theorem flow_66 : flowChunk 66 = true := by decide +kernel
theorem flow_67 : flowChunk 67 = true := by decide +kernel
theorem flow_68 : flowChunk 68 = true := by decide +kernel
theorem flow_69 : flowChunk 69 = true := by decide +kernel
theorem flow_70 : flowChunk 70 = true := by decide +kernel
theorem flow_71 : flowChunk 71 = true := by decide +kernel

end STune.Split.Control
