import SDscan.Split.Line.LinkChecks.G00

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_7 : linkChunk 7 = true := by decide +kernel
theorem link_chunk_8 : linkChunk 8 = true := by decide +kernel
theorem link_chunk_9 : linkChunk 9 = true := by decide +kernel
theorem link_chunk_10 : linkChunk 10 = true := by decide +kernel
theorem link_chunk_11 : linkChunk 11 = true := by decide +kernel
theorem link_chunk_12 : linkChunk 12 = true := by decide +kernel
theorem link_chunk_13 : linkChunk 13 = true := by decide +kernel

end SDscan.Split.Line
