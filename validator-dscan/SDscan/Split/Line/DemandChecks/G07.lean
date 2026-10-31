import SDscan.Split.Line.DemandChecks.G06

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_49 : demandChunk 49 = true := by decide +kernel
theorem demand_chunk_50 : demandChunk 50 = true := by decide +kernel
theorem demand_chunk_51 : demandChunk 51 = true := by decide +kernel
theorem demand_chunk_52 : demandChunk 52 = true := by decide +kernel
theorem demand_chunk_53 : demandChunk 53 = true := by decide +kernel
theorem demand_chunk_54 : demandChunk 54 = true := by decide +kernel
theorem demand_chunk_55 : demandChunk 55 = true := by decide +kernel

end SDscan.Split.Line
