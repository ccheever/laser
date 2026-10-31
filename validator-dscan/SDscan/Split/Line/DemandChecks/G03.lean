import SDscan.Split.Line.DemandChecks.G02

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_21 : demandChunk 21 = true := by decide +kernel
theorem demand_chunk_22 : demandChunk 22 = true := by decide +kernel
theorem demand_chunk_23 : demandChunk 23 = true := by decide +kernel
theorem demand_chunk_24 : demandChunk 24 = true := by decide +kernel
theorem demand_chunk_25 : demandChunk 25 = true := by decide +kernel
theorem demand_chunk_26 : demandChunk 26 = true := by decide +kernel
theorem demand_chunk_27 : demandChunk 27 = true := by decide +kernel

end SDscan.Split.Line
