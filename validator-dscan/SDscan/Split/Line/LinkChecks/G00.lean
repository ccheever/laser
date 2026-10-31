import SDscan.Split.Line.LinkData

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_0 : linkChunk 0 = true := by decide +kernel
theorem link_chunk_1 : linkChunk 1 = true := by decide +kernel
theorem link_chunk_2 : linkChunk 2 = true := by decide +kernel
theorem link_chunk_3 : linkChunk 3 = true := by decide +kernel
theorem link_chunk_4 : linkChunk 4 = true := by decide +kernel
theorem link_chunk_5 : linkChunk 5 = true := by decide +kernel
theorem link_chunk_6 : linkChunk 6 = true := by decide +kernel

end SDscan.Split.Line
