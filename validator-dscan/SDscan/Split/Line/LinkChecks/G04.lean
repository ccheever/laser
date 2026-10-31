import SDscan.Split.Line.LinkChecks.G03

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_28 : linkChunk 28 = true := by decide +kernel
theorem link_chunk_29 : linkChunk 29 = true := by decide +kernel
theorem link_chunk_30 : linkChunk 30 = true := by decide +kernel
theorem link_chunk_31 : linkChunk 31 = true := by decide +kernel
theorem link_chunk_32 : linkChunk 32 = true := by decide +kernel
theorem link_chunk_33 : linkChunk 33 = true := by decide +kernel
theorem link_chunk_34 : linkChunk 34 = true := by decide +kernel

end SDscan.Split.Line
