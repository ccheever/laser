import STune.Split.Control.FlowFacts.G05

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_48 : flowChunk 48 = true := by decide +kernel
theorem flow_49 : flowChunk 49 = true := by decide +kernel
theorem flow_50 : flowChunk 50 = true := by decide +kernel
theorem flow_51 : flowChunk 51 = true := by decide +kernel
theorem flow_52 : flowChunk 52 = true := by decide +kernel
theorem flow_53 : flowChunk 53 = true := by decide +kernel
theorem flow_54 : flowChunk 54 = true := by decide +kernel
theorem flow_55 : flowChunk 55 = true := by decide +kernel

end STune.Split.Control
