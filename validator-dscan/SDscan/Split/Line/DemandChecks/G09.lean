import SDscan.Split.Line.DemandChecks.G08

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the local live-demand proposal.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem demand_chunk_63 : demandChunk 63 = true := by decide +kernel
theorem demand_chunk_64 : demandChunk 64 = true := by decide +kernel
theorem demand_chunk_65 : demandChunk 65 = true := by decide +kernel
theorem demand_chunk_66 : demandChunk 66 = true := by decide +kernel
theorem demand_chunk_67 : demandChunk 67 = true := by decide +kernel
theorem demand_chunk_68 : demandChunk 68 = true := by decide +kernel
theorem demand_chunk_69 : demandChunk 69 = true := by decide +kernel

end SDscan.Split.Line
