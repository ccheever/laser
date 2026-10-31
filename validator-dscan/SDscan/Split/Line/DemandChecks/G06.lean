import SDscan.Split.Line.DemandChecks.G05

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_42 : demandChunk 42 = true := by decide +kernel
theorem demand_chunk_43 : demandChunk 43 = true := by decide +kernel
theorem demand_chunk_44 : demandChunk 44 = true := by decide +kernel
theorem demand_chunk_45 : demandChunk 45 = true := by decide +kernel
theorem demand_chunk_46 : demandChunk 46 = true := by decide +kernel
theorem demand_chunk_47 : demandChunk 47 = true := by decide +kernel
theorem demand_chunk_48 : demandChunk 48 = true := by decide +kernel

end SDscan.Split.Line
