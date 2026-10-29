import SClean.RowCoverage

namespace SClean.RowCoverageParts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame15_chunk01 : RowCoverage.frameChunk 15 1 = true := by decide +kernel
theorem frame15_chunk02 : RowCoverage.frameChunk 15 2 = true := by decide +kernel
theorem frame15_chunk03 : RowCoverage.frameChunk 15 3 = true := by decide +kernel
theorem frame15_chunk04 : RowCoverage.frameChunk 15 4 = true := by decide +kernel
theorem frame15_chunk05 : RowCoverage.frameChunk 15 5 = true := by decide +kernel
theorem frame15_chunk06 : RowCoverage.frameChunk 15 6 = true := by decide +kernel
theorem frame15_chunk07 : RowCoverage.frameChunk 15 7 = true := by decide +kernel
theorem frame15_chunk08 : RowCoverage.frameChunk 15 8 = true := by decide +kernel
theorem frame15_chunk09 : RowCoverage.frameChunk 15 9 = true := by decide +kernel
theorem frame15_chunk10 : RowCoverage.frameChunk 15 10 = true := by decide +kernel
theorem frame16_chunk00 : RowCoverage.frameChunk 16 0 = true := by decide +kernel
theorem frame17_chunk00 : RowCoverage.frameChunk 17 0 = true := by decide +kernel
theorem frame18_chunk00 : RowCoverage.frameChunk 18 0 = true := by decide +kernel
theorem frame19_chunk00 : RowCoverage.frameChunk 19 0 = true := by decide +kernel
theorem frame20_chunk00 : RowCoverage.frameChunk 20 0 = true := by decide +kernel
theorem frame21_chunk00 : RowCoverage.frameChunk 21 0 = true := by decide +kernel

end SClean.RowCoverageParts
