import SDscan.Split.Line.DemandChecks.G03

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_28 : demandChunk 28 = true := by decide +kernel
theorem demand_chunk_29 : demandChunk 29 = true := by decide +kernel
theorem demand_chunk_30 : demandChunk 30 = true := by decide +kernel
theorem demand_chunk_31 : demandChunk 31 = true := by decide +kernel
theorem demand_chunk_32 : demandChunk 32 = true := by decide +kernel
theorem demand_chunk_33 : demandChunk 33 = true := by decide +kernel
theorem demand_chunk_34 : demandChunk 34 = true := by decide +kernel

end SDscan.Split.Line
