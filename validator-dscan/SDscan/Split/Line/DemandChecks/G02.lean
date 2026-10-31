import SDscan.Split.Line.DemandChecks.G01

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_14 : demandChunk 14 = true := by decide +kernel
theorem demand_chunk_15 : demandChunk 15 = true := by decide +kernel
theorem demand_chunk_16 : demandChunk 16 = true := by decide +kernel
theorem demand_chunk_17 : demandChunk 17 = true := by decide +kernel
theorem demand_chunk_18 : demandChunk 18 = true := by decide +kernel
theorem demand_chunk_19 : demandChunk 19 = true := by decide +kernel
theorem demand_chunk_20 : demandChunk 20 = true := by decide +kernel

end SDscan.Split.Line
