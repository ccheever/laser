import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame04_chunk10 : RowCoverage.frameChunk 4 10 = true := by decide +kernel
theorem frame04_chunk11 : RowCoverage.frameChunk 4 11 = true := by decide +kernel
theorem frame04_chunk12 : RowCoverage.frameChunk 4 12 = true := by decide +kernel
theorem frame04_chunk13 : RowCoverage.frameChunk 4 13 = true := by decide +kernel
theorem frame04_chunk14 : RowCoverage.frameChunk 4 14 = true := by decide +kernel
theorem frame04_chunk15 : RowCoverage.frameChunk 4 15 = true := by decide +kernel
theorem frame04_chunk16 : RowCoverage.frameChunk 4 16 = true := by decide +kernel
theorem frame04_chunk17 : RowCoverage.frameChunk 4 17 = true := by decide +kernel
theorem frame04_chunk18 : RowCoverage.frameChunk 4 18 = true := by decide +kernel
theorem frame04_chunk19 : RowCoverage.frameChunk 4 19 = true := by decide +kernel
theorem frame04_chunk20 : RowCoverage.frameChunk 4 20 = true := by decide +kernel
theorem frame04_chunk21 : RowCoverage.frameChunk 4 21 = true := by decide +kernel
theorem frame04_chunk22 : RowCoverage.frameChunk 4 22 = true := by decide +kernel
theorem frame04_chunk23 : RowCoverage.frameChunk 4 23 = true := by decide +kernel
theorem frame04_chunk24 : RowCoverage.frameChunk 4 24 = true := by decide +kernel
theorem frame04_chunk25 : RowCoverage.frameChunk 4 25 = true := by decide +kernel

end SClean.RowCoverageParts
