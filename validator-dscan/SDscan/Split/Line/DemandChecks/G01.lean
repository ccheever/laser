import SDscan.Split.Line.DemandChecks.G00

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_7 : demandChunk 7 = true := by decide +kernel
theorem demand_chunk_8 : demandChunk 8 = true := by decide +kernel
theorem demand_chunk_9 : demandChunk 9 = true := by decide +kernel
theorem demand_chunk_10 : demandChunk 10 = true := by decide +kernel
theorem demand_chunk_11 : demandChunk 11 = true := by decide +kernel
theorem demand_chunk_12 : demandChunk 12 = true := by decide +kernel
theorem demand_chunk_13 : demandChunk 13 = true := by decide +kernel

end SDscan.Split.Line
