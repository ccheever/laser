import SDscan.Split.Line.LinkChecks.G02

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_21 : linkChunk 21 = true := by decide +kernel
theorem link_chunk_22 : linkChunk 22 = true := by decide +kernel
theorem link_chunk_23 : linkChunk 23 = true := by decide +kernel
theorem link_chunk_24 : linkChunk 24 = true := by decide +kernel
theorem link_chunk_25 : linkChunk 25 = true := by decide +kernel
theorem link_chunk_26 : linkChunk 26 = true := by decide +kernel
theorem link_chunk_27 : linkChunk 27 = true := by decide +kernel

end SDscan.Split.Line
