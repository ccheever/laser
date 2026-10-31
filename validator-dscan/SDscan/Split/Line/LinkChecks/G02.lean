import SDscan.Split.Line.LinkChecks.G01

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_14 : linkChunk 14 = true := by decide +kernel
theorem link_chunk_15 : linkChunk 15 = true := by decide +kernel
theorem link_chunk_16 : linkChunk 16 = true := by decide +kernel
theorem link_chunk_17 : linkChunk 17 = true := by decide +kernel
theorem link_chunk_18 : linkChunk 18 = true := by decide +kernel
theorem link_chunk_19 : linkChunk 19 = true := by decide +kernel
theorem link_chunk_20 : linkChunk 20 = true := by decide +kernel

end SDscan.Split.Line
