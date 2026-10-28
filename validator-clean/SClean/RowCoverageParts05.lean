import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame04_chunk26 : RowCoverage.frameChunk 4 26 = true := by decide +kernel
theorem frame04_chunk27 : RowCoverage.frameChunk 4 27 = true := by decide +kernel
theorem frame04_chunk28 : RowCoverage.frameChunk 4 28 = true := by decide +kernel
theorem frame04_chunk29 : RowCoverage.frameChunk 4 29 = true := by decide +kernel
theorem frame04_chunk30 : RowCoverage.frameChunk 4 30 = true := by decide +kernel
theorem frame04_chunk31 : RowCoverage.frameChunk 4 31 = true := by decide +kernel
theorem frame04_chunk32 : RowCoverage.frameChunk 4 32 = true := by decide +kernel
theorem frame04_chunk33 : RowCoverage.frameChunk 4 33 = true := by decide +kernel
theorem frame04_chunk34 : RowCoverage.frameChunk 4 34 = true := by decide +kernel
theorem frame05_chunk00 : RowCoverage.frameChunk 5 0 = true := by decide +kernel
theorem frame06_chunk00 : RowCoverage.frameChunk 6 0 = true := by decide +kernel
theorem frame06_chunk01 : RowCoverage.frameChunk 6 1 = true := by decide +kernel
theorem frame06_chunk02 : RowCoverage.frameChunk 6 2 = true := by decide +kernel
theorem frame06_chunk03 : RowCoverage.frameChunk 6 3 = true := by decide +kernel
theorem frame06_chunk04 : RowCoverage.frameChunk 6 4 = true := by decide +kernel
theorem frame06_chunk05 : RowCoverage.frameChunk 6 5 = true := by decide +kernel

end SClean.RowCoverageParts
