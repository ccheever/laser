import SDscan.Split.Line.LinkChecks.G04

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_35 : linkChunk 35 = true := by decide +kernel
theorem link_chunk_36 : linkChunk 36 = true := by decide +kernel
theorem link_chunk_37 : linkChunk 37 = true := by decide +kernel
theorem link_chunk_38 : linkChunk 38 = true := by decide +kernel
theorem link_chunk_39 : linkChunk 39 = true := by decide +kernel
theorem link_chunk_40 : linkChunk 40 = true := by decide +kernel
theorem link_chunk_41 : linkChunk 41 = true := by decide +kernel

end SDscan.Split.Line
