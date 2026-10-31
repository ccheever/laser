import SDscan.Split.Line.LinkChecks.G07

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_56 : linkChunk 56 = true := by decide +kernel
theorem link_chunk_57 : linkChunk 57 = true := by decide +kernel
theorem link_chunk_58 : linkChunk 58 = true := by decide +kernel
theorem link_chunk_59 : linkChunk 59 = true := by decide +kernel
theorem link_chunk_60 : linkChunk 60 = true := by decide +kernel
theorem link_chunk_61 : linkChunk 61 = true := by decide +kernel
theorem link_chunk_62 : linkChunk 62 = true := by decide +kernel

end SDscan.Split.Line
