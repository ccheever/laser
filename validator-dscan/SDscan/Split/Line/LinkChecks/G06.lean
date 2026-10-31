import SDscan.Split.Line.LinkChecks.G05

-- @ref LLP 0002.003#34-producers — check saved-link protocol forms per bounded source region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem link_chunk_42 : linkChunk 42 = true := by decide +kernel
theorem link_chunk_43 : linkChunk 43 = true := by decide +kernel
theorem link_chunk_44 : linkChunk 44 = true := by decide +kernel
theorem link_chunk_45 : linkChunk 45 = true := by decide +kernel
theorem link_chunk_46 : linkChunk 46 = true := by decide +kernel
theorem link_chunk_47 : linkChunk 47 = true := by decide +kernel
theorem link_chunk_48 : linkChunk 48 = true := by decide +kernel

end SDscan.Split.Line
