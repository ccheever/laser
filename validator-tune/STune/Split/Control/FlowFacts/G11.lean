import STune.Split.Control.FlowFacts.G10

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_88 : flowChunk 88 = true := by decide +kernel
theorem flow_89 : flowChunk 89 = true := by decide +kernel
theorem flow_90 : flowChunk 90 = true := by decide +kernel
theorem flow_91 : flowChunk 91 = true := by decide +kernel
theorem flow_92 : flowChunk 92 = true := by decide +kernel
theorem flow_93 : flowChunk 93 = true := by decide +kernel
theorem flow_94 : flowChunk 94 = true := by decide +kernel

end STune.Split.Control
