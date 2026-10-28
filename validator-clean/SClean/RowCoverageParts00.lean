import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame00_chunk00 : RowCoverage.frameChunk 0 0 = true := by decide +kernel
theorem frame00_chunk01 : RowCoverage.frameChunk 0 1 = true := by decide +kernel
theorem frame00_chunk02 : RowCoverage.frameChunk 0 2 = true := by decide +kernel
theorem frame00_chunk03 : RowCoverage.frameChunk 0 3 = true := by decide +kernel
theorem frame00_chunk04 : RowCoverage.frameChunk 0 4 = true := by decide +kernel
theorem frame00_chunk05 : RowCoverage.frameChunk 0 5 = true := by decide +kernel
theorem frame00_chunk06 : RowCoverage.frameChunk 0 6 = true := by decide +kernel
theorem frame00_chunk07 : RowCoverage.frameChunk 0 7 = true := by decide +kernel
theorem frame00_chunk08 : RowCoverage.frameChunk 0 8 = true := by decide +kernel
theorem frame00_chunk09 : RowCoverage.frameChunk 0 9 = true := by decide +kernel
theorem frame00_chunk10 : RowCoverage.frameChunk 0 10 = true := by decide +kernel
theorem frame00_chunk11 : RowCoverage.frameChunk 0 11 = true := by decide +kernel
theorem frame00_chunk12 : RowCoverage.frameChunk 0 12 = true := by decide +kernel
theorem frame00_chunk13 : RowCoverage.frameChunk 0 13 = true := by decide +kernel
theorem frame00_chunk14 : RowCoverage.frameChunk 0 14 = true := by decide +kernel
theorem frame00_chunk15 : RowCoverage.frameChunk 0 15 = true := by decide +kernel

end SClean.RowCoverageParts
