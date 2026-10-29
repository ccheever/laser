import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame06_chunk06 : RowCoverage.frameChunk 6 6 = true := by decide +kernel
theorem frame06_chunk07 : RowCoverage.frameChunk 6 7 = true := by decide +kernel
theorem frame06_chunk08 : RowCoverage.frameChunk 6 8 = true := by decide +kernel
theorem frame06_chunk09 : RowCoverage.frameChunk 6 9 = true := by decide +kernel
theorem frame06_chunk10 : RowCoverage.frameChunk 6 10 = true := by decide +kernel
theorem frame06_chunk11 : RowCoverage.frameChunk 6 11 = true := by decide +kernel
theorem frame06_chunk12 : RowCoverage.frameChunk 6 12 = true := by decide +kernel
theorem frame06_chunk13 : RowCoverage.frameChunk 6 13 = true := by decide +kernel
theorem frame06_chunk14 : RowCoverage.frameChunk 6 14 = true := by decide +kernel
theorem frame06_chunk15 : RowCoverage.frameChunk 6 15 = true := by decide +kernel
theorem frame06_chunk16 : RowCoverage.frameChunk 6 16 = true := by decide +kernel
theorem frame06_chunk17 : RowCoverage.frameChunk 6 17 = true := by decide +kernel
theorem frame06_chunk18 : RowCoverage.frameChunk 6 18 = true := by decide +kernel
theorem frame07_chunk00 : RowCoverage.frameChunk 7 0 = true := by decide +kernel
theorem frame08_chunk00 : RowCoverage.frameChunk 8 0 = true := by decide +kernel
theorem frame08_chunk01 : RowCoverage.frameChunk 8 1 = true := by decide +kernel

end SClean.RowCoverageParts
