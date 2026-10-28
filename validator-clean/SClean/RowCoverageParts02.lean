import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame01_chunk07 : RowCoverage.frameChunk 1 7 = true := by decide +kernel
theorem frame01_chunk08 : RowCoverage.frameChunk 1 8 = true := by decide +kernel
theorem frame02_chunk00 : RowCoverage.frameChunk 2 0 = true := by decide +kernel
theorem frame03_chunk00 : RowCoverage.frameChunk 3 0 = true := by decide +kernel
theorem frame03_chunk01 : RowCoverage.frameChunk 3 1 = true := by decide +kernel
theorem frame03_chunk02 : RowCoverage.frameChunk 3 2 = true := by decide +kernel
theorem frame03_chunk03 : RowCoverage.frameChunk 3 3 = true := by decide +kernel
theorem frame03_chunk04 : RowCoverage.frameChunk 3 4 = true := by decide +kernel
theorem frame03_chunk05 : RowCoverage.frameChunk 3 5 = true := by decide +kernel
theorem frame03_chunk06 : RowCoverage.frameChunk 3 6 = true := by decide +kernel
theorem frame03_chunk07 : RowCoverage.frameChunk 3 7 = true := by decide +kernel
theorem frame03_chunk08 : RowCoverage.frameChunk 3 8 = true := by decide +kernel
theorem frame03_chunk09 : RowCoverage.frameChunk 3 9 = true := by decide +kernel
theorem frame03_chunk10 : RowCoverage.frameChunk 3 10 = true := by decide +kernel
theorem frame03_chunk11 : RowCoverage.frameChunk 3 11 = true := by decide +kernel
theorem frame03_chunk12 : RowCoverage.frameChunk 3 12 = true := by decide +kernel

end SClean.RowCoverageParts
