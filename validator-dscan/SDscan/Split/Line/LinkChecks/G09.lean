import SDscan.Split.Line.LinkChecks.G08

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_63 : linkChunk 63 = true := by decide +kernel
theorem link_chunk_64 : linkChunk 64 = true := by decide +kernel
theorem link_chunk_65 : linkChunk 65 = true := by decide +kernel
theorem link_chunk_66 : linkChunk 66 = true := by decide +kernel
theorem link_chunk_67 : linkChunk 67 = true := by decide +kernel
theorem link_chunk_68 : linkChunk 68 = true := by decide +kernel
theorem link_chunk_69 : linkChunk 69 = true := by decide +kernel

end SDscan.Split.Line
