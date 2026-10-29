import SClean.RowCoverageParts06
import SClean.RowCoverageParts07
import SClean.RowCoverageParts08

namespace SClean.RowCoverageFacts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_08 : RowCoverage.frameShape 8 = true := by
  apply RowCoverage.of_chunks 8 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 2 := bound
  have choices : chunk = 0 ∨ chunk = 1 := by omega
  rcases choices with h0 | h1
  · subst chunk
    exact RowCoverageParts.frame08_chunk00
  · subst chunk
    exact RowCoverageParts.frame08_chunk01

theorem frame_09 : RowCoverage.frameShape 9 = true := by
  apply RowCoverage.of_chunks 9 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame09_chunk00

theorem frame_10 : RowCoverage.frameShape 10 = true := by
  apply RowCoverage.of_chunks 10 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame10_chunk00

theorem frame_11 : RowCoverage.frameShape 11 = true := by
  apply RowCoverage.of_chunks 11 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame11_chunk00

theorem frame_12 : RowCoverage.frameShape 12 = true := by
  apply RowCoverage.of_chunks 12 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 10 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9
  · subst chunk
    exact RowCoverageParts.frame12_chunk00
  · subst chunk
    exact RowCoverageParts.frame12_chunk01
  · subst chunk
    exact RowCoverageParts.frame12_chunk02
  · subst chunk
    exact RowCoverageParts.frame12_chunk03
  · subst chunk
    exact RowCoverageParts.frame12_chunk04
  · subst chunk
    exact RowCoverageParts.frame12_chunk05
  · subst chunk
    exact RowCoverageParts.frame12_chunk06
  · subst chunk
    exact RowCoverageParts.frame12_chunk07
  · subst chunk
    exact RowCoverageParts.frame12_chunk08
  · subst chunk
    exact RowCoverageParts.frame12_chunk09

theorem frame_13 : RowCoverage.frameShape 13 = true := by
  apply RowCoverage.of_chunks 13 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame13_chunk00

theorem frame_14 : RowCoverage.frameShape 14 = true := by
  apply RowCoverage.of_chunks 14 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame14_chunk00

theorem frame_15 : RowCoverage.frameShape 15 = true := by
  apply RowCoverage.of_chunks 15 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 11 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 ∨ chunk = 10 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10
  · subst chunk
    exact RowCoverageParts.frame15_chunk00
  · subst chunk
    exact RowCoverageParts.frame15_chunk01
  · subst chunk
    exact RowCoverageParts.frame15_chunk02
  · subst chunk
    exact RowCoverageParts.frame15_chunk03
  · subst chunk
    exact RowCoverageParts.frame15_chunk04
  · subst chunk
    exact RowCoverageParts.frame15_chunk05
  · subst chunk
    exact RowCoverageParts.frame15_chunk06
  · subst chunk
    exact RowCoverageParts.frame15_chunk07
  · subst chunk
    exact RowCoverageParts.frame15_chunk08
  · subst chunk
    exact RowCoverageParts.frame15_chunk09
  · subst chunk
    exact RowCoverageParts.frame15_chunk10

end SClean.RowCoverageFacts
