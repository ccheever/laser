import SDscan.Split.Line.DemandChecks.G04

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_35 : demandChunk 35 = true := by decide +kernel
theorem demand_chunk_36 : demandChunk 36 = true := by decide +kernel
theorem demand_chunk_37 : demandChunk 37 = true := by decide +kernel
theorem demand_chunk_38 : demandChunk 38 = true := by decide +kernel
theorem demand_chunk_39 : demandChunk 39 = true := by decide +kernel
theorem demand_chunk_40 : demandChunk 40 = true := by decide +kernel
theorem demand_chunk_41 : demandChunk 41 = true := by decide +kernel

end SDscan.Split.Line
