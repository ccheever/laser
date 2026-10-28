import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame09_chunk00 : RowCoverage.frameChunk 9 0 = true := by decide +kernel
theorem frame10_chunk00 : RowCoverage.frameChunk 10 0 = true := by decide +kernel
theorem frame11_chunk00 : RowCoverage.frameChunk 11 0 = true := by decide +kernel
theorem frame12_chunk00 : RowCoverage.frameChunk 12 0 = true := by decide +kernel
theorem frame12_chunk01 : RowCoverage.frameChunk 12 1 = true := by decide +kernel
theorem frame12_chunk02 : RowCoverage.frameChunk 12 2 = true := by decide +kernel
theorem frame12_chunk03 : RowCoverage.frameChunk 12 3 = true := by decide +kernel
theorem frame12_chunk04 : RowCoverage.frameChunk 12 4 = true := by decide +kernel
theorem frame12_chunk05 : RowCoverage.frameChunk 12 5 = true := by decide +kernel
theorem frame12_chunk06 : RowCoverage.frameChunk 12 6 = true := by decide +kernel
theorem frame12_chunk07 : RowCoverage.frameChunk 12 7 = true := by decide +kernel
theorem frame12_chunk08 : RowCoverage.frameChunk 12 8 = true := by decide +kernel
theorem frame12_chunk09 : RowCoverage.frameChunk 12 9 = true := by decide +kernel
theorem frame13_chunk00 : RowCoverage.frameChunk 13 0 = true := by decide +kernel
theorem frame14_chunk00 : RowCoverage.frameChunk 14 0 = true := by decide +kernel
theorem frame15_chunk00 : RowCoverage.frameChunk 15 0 = true := by decide +kernel

end SClean.RowCoverageParts
