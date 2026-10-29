import SClean.RowCoverageParts08

namespace SClean.RowCoverageFacts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_16 : RowCoverage.frameShape 16 = true := by
  apply RowCoverage.of_chunks 16 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame16_chunk00

theorem frame_17 : RowCoverage.frameShape 17 = true := by
  apply RowCoverage.of_chunks 17 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame17_chunk00

theorem frame_18 : RowCoverage.frameShape 18 = true := by
  apply RowCoverage.of_chunks 18 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame18_chunk00

theorem frame_19 : RowCoverage.frameShape 19 = true := by
  apply RowCoverage.of_chunks 19 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame19_chunk00

theorem frame_20 : RowCoverage.frameShape 20 = true := by
  apply RowCoverage.of_chunks 20 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame20_chunk00

theorem frame_21 : RowCoverage.frameShape 21 = true := by
  apply RowCoverage.of_chunks 21 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame21_chunk00

end SClean.RowCoverageFacts
