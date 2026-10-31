import SDscan.Split.Line.DemandData

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_0 : demandChunk 0 = true := by decide +kernel
theorem demand_chunk_1 : demandChunk 1 = true := by decide +kernel
theorem demand_chunk_2 : demandChunk 2 = true := by decide +kernel
theorem demand_chunk_3 : demandChunk 3 = true := by decide +kernel
theorem demand_chunk_4 : demandChunk 4 = true := by decide +kernel
theorem demand_chunk_5 : demandChunk 5 = true := by decide +kernel
theorem demand_chunk_6 : demandChunk 6 = true := by decide +kernel

end SDscan.Split.Line
