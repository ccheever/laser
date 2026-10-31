import SDscan.Split.Line.LinkChecks.G06

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_49 : linkChunk 49 = true := by decide +kernel
theorem link_chunk_50 : linkChunk 50 = true := by decide +kernel
theorem link_chunk_51 : linkChunk 51 = true := by decide +kernel
theorem link_chunk_52 : linkChunk 52 = true := by decide +kernel
theorem link_chunk_53 : linkChunk 53 = true := by decide +kernel
theorem link_chunk_54 : linkChunk 54 = true := by decide +kernel
theorem link_chunk_55 : linkChunk 55 = true := by decide +kernel

end SDscan.Split.Line
