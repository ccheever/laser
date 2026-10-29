import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame03_chunk13 : RowCoverage.frameChunk 3 13 = true := by decide +kernel
theorem frame03_chunk14 : RowCoverage.frameChunk 3 14 = true := by decide +kernel
theorem frame03_chunk15 : RowCoverage.frameChunk 3 15 = true := by decide +kernel
theorem frame03_chunk16 : RowCoverage.frameChunk 3 16 = true := by decide +kernel
theorem frame03_chunk17 : RowCoverage.frameChunk 3 17 = true := by decide +kernel
theorem frame03_chunk18 : RowCoverage.frameChunk 3 18 = true := by decide +kernel
theorem frame04_chunk00 : RowCoverage.frameChunk 4 0 = true := by decide +kernel
theorem frame04_chunk01 : RowCoverage.frameChunk 4 1 = true := by decide +kernel
theorem frame04_chunk02 : RowCoverage.frameChunk 4 2 = true := by decide +kernel
theorem frame04_chunk03 : RowCoverage.frameChunk 4 3 = true := by decide +kernel
theorem frame04_chunk04 : RowCoverage.frameChunk 4 4 = true := by decide +kernel
theorem frame04_chunk05 : RowCoverage.frameChunk 4 5 = true := by decide +kernel
theorem frame04_chunk06 : RowCoverage.frameChunk 4 6 = true := by decide +kernel
theorem frame04_chunk07 : RowCoverage.frameChunk 4 7 = true := by decide +kernel
theorem frame04_chunk08 : RowCoverage.frameChunk 4 8 = true := by decide +kernel
theorem frame04_chunk09 : RowCoverage.frameChunk 4 9 = true := by decide +kernel

end SClean.RowCoverageParts
