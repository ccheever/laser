import SDscan.Split.Line.DemandChecks.G07

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_56 : demandChunk 56 = true := by decide +kernel
theorem demand_chunk_57 : demandChunk 57 = true := by decide +kernel
theorem demand_chunk_58 : demandChunk 58 = true := by decide +kernel
theorem demand_chunk_59 : demandChunk 59 = true := by decide +kernel
theorem demand_chunk_60 : demandChunk 60 = true := by decide +kernel
theorem demand_chunk_61 : demandChunk 61 = true := by decide +kernel
theorem demand_chunk_62 : demandChunk 62 = true := by decide +kernel

end SDscan.Split.Line
