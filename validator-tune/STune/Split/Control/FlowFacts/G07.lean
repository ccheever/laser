import STune.Split.Control.FlowFacts.G06

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_56 : flowChunk 56 = true := by decide +kernel
theorem flow_57 : flowChunk 57 = true := by decide +kernel
theorem flow_58 : flowChunk 58 = true := by decide +kernel
theorem flow_59 : flowChunk 59 = true := by decide +kernel
theorem flow_60 : flowChunk 60 = true := by decide +kernel
theorem flow_61 : flowChunk 61 = true := by decide +kernel
theorem flow_62 : flowChunk 62 = true := by decide +kernel
theorem flow_63 : flowChunk 63 = true := by decide +kernel

end STune.Split.Control
