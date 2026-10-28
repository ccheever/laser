import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame00_chunk16 : RowCoverage.frameChunk 0 16 = true := by decide +kernel
theorem frame00_chunk17 : RowCoverage.frameChunk 0 17 = true := by decide +kernel
theorem frame00_chunk18 : RowCoverage.frameChunk 0 18 = true := by decide +kernel
theorem frame00_chunk19 : RowCoverage.frameChunk 0 19 = true := by decide +kernel
theorem frame00_chunk20 : RowCoverage.frameChunk 0 20 = true := by decide +kernel
theorem frame00_chunk21 : RowCoverage.frameChunk 0 21 = true := by decide +kernel
theorem frame00_chunk22 : RowCoverage.frameChunk 0 22 = true := by decide +kernel
theorem frame00_chunk23 : RowCoverage.frameChunk 0 23 = true := by decide +kernel
theorem frame00_chunk24 : RowCoverage.frameChunk 0 24 = true := by decide +kernel
theorem frame01_chunk00 : RowCoverage.frameChunk 1 0 = true := by decide +kernel
theorem frame01_chunk01 : RowCoverage.frameChunk 1 1 = true := by decide +kernel
theorem frame01_chunk02 : RowCoverage.frameChunk 1 2 = true := by decide +kernel
theorem frame01_chunk03 : RowCoverage.frameChunk 1 3 = true := by decide +kernel
theorem frame01_chunk04 : RowCoverage.frameChunk 1 4 = true := by decide +kernel
theorem frame01_chunk05 : RowCoverage.frameChunk 1 5 = true := by decide +kernel
theorem frame01_chunk06 : RowCoverage.frameChunk 1 6 = true := by decide +kernel

end SClean.RowCoverageParts
