import STune.Split.Control.FlowFacts.G08

-- @ref LLP 0002.003#34-producers — kernel-check a bounded group of instruction side conditions.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_72 : flowChunk 72 = true := by decide +kernel
theorem flow_73 : flowChunk 73 = true := by decide +kernel
theorem flow_74 : flowChunk 74 = true := by decide +kernel
theorem flow_75 : flowChunk 75 = true := by decide +kernel
theorem flow_76 : flowChunk 76 = true := by decide +kernel
theorem flow_77 : flowChunk 77 = true := by decide +kernel
theorem flow_78 : flowChunk 78 = true := by decide +kernel
theorem flow_79 : flowChunk 79 = true := by decide +kernel

end STune.Split.Control
