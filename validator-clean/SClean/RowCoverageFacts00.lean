import SClean.RowCoverageParts00
import SClean.RowCoverageParts01
import SClean.RowCoverageParts02
import SClean.RowCoverageParts03
import SClean.RowCoverageParts04
import SClean.RowCoverageParts05
import SClean.RowCoverageParts06

namespace SClean.RowCoverageFacts
-- @ref LLP 0002.003#34-producers — check coordinate coverage in bounded kernel chunks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_00 : RowCoverage.frameShape 0 = true := by
  apply RowCoverage.of_chunks 0 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 25 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 ∨ chunk = 10 ∨ chunk = 11 ∨ chunk = 12 ∨ chunk = 13 ∨ chunk = 14 ∨ chunk = 15 ∨ chunk = 16 ∨ chunk = 17 ∨ chunk = 18 ∨ chunk = 19 ∨ chunk = 20 ∨ chunk = 21 ∨ chunk = 22 ∨ chunk = 23 ∨ chunk = 24 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24
  · subst chunk
    exact RowCoverageParts.frame00_chunk00
  · subst chunk
    exact RowCoverageParts.frame00_chunk01
  · subst chunk
    exact RowCoverageParts.frame00_chunk02
  · subst chunk
    exact RowCoverageParts.frame00_chunk03
  · subst chunk
    exact RowCoverageParts.frame00_chunk04
  · subst chunk
    exact RowCoverageParts.frame00_chunk05
  · subst chunk
    exact RowCoverageParts.frame00_chunk06
  · subst chunk
    exact RowCoverageParts.frame00_chunk07
  · subst chunk
    exact RowCoverageParts.frame00_chunk08
  · subst chunk
    exact RowCoverageParts.frame00_chunk09
  · subst chunk
    exact RowCoverageParts.frame00_chunk10
  · subst chunk
    exact RowCoverageParts.frame00_chunk11
  · subst chunk
    exact RowCoverageParts.frame00_chunk12
  · subst chunk
    exact RowCoverageParts.frame00_chunk13
  · subst chunk
    exact RowCoverageParts.frame00_chunk14
  · subst chunk
    exact RowCoverageParts.frame00_chunk15
  · subst chunk
    exact RowCoverageParts.frame00_chunk16
  · subst chunk
    exact RowCoverageParts.frame00_chunk17
  · subst chunk
    exact RowCoverageParts.frame00_chunk18
  · subst chunk
    exact RowCoverageParts.frame00_chunk19
  · subst chunk
    exact RowCoverageParts.frame00_chunk20
  · subst chunk
    exact RowCoverageParts.frame00_chunk21
  · subst chunk
    exact RowCoverageParts.frame00_chunk22
  · subst chunk
    exact RowCoverageParts.frame00_chunk23
  · subst chunk
    exact RowCoverageParts.frame00_chunk24

theorem frame_01 : RowCoverage.frameShape 1 = true := by
  apply RowCoverage.of_chunks 1 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 9 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8
  · subst chunk
    exact RowCoverageParts.frame01_chunk00
  · subst chunk
    exact RowCoverageParts.frame01_chunk01
  · subst chunk
    exact RowCoverageParts.frame01_chunk02
  · subst chunk
    exact RowCoverageParts.frame01_chunk03
  · subst chunk
    exact RowCoverageParts.frame01_chunk04
  · subst chunk
    exact RowCoverageParts.frame01_chunk05
  · subst chunk
    exact RowCoverageParts.frame01_chunk06
  · subst chunk
    exact RowCoverageParts.frame01_chunk07
  · subst chunk
    exact RowCoverageParts.frame01_chunk08

theorem frame_02 : RowCoverage.frameShape 2 = true := by
  apply RowCoverage.of_chunks 2 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame02_chunk00

theorem frame_03 : RowCoverage.frameShape 3 = true := by
  apply RowCoverage.of_chunks 3 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 19 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 ∨ chunk = 10 ∨ chunk = 11 ∨ chunk = 12 ∨ chunk = 13 ∨ chunk = 14 ∨ chunk = 15 ∨ chunk = 16 ∨ chunk = 17 ∨ chunk = 18 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18
  · subst chunk
    exact RowCoverageParts.frame03_chunk00
  · subst chunk
    exact RowCoverageParts.frame03_chunk01
  · subst chunk
    exact RowCoverageParts.frame03_chunk02
  · subst chunk
    exact RowCoverageParts.frame03_chunk03
  · subst chunk
    exact RowCoverageParts.frame03_chunk04
  · subst chunk
    exact RowCoverageParts.frame03_chunk05
  · subst chunk
    exact RowCoverageParts.frame03_chunk06
  · subst chunk
    exact RowCoverageParts.frame03_chunk07
  · subst chunk
    exact RowCoverageParts.frame03_chunk08
  · subst chunk
    exact RowCoverageParts.frame03_chunk09
  · subst chunk
    exact RowCoverageParts.frame03_chunk10
  · subst chunk
    exact RowCoverageParts.frame03_chunk11
  · subst chunk
    exact RowCoverageParts.frame03_chunk12
  · subst chunk
    exact RowCoverageParts.frame03_chunk13
  · subst chunk
    exact RowCoverageParts.frame03_chunk14
  · subst chunk
    exact RowCoverageParts.frame03_chunk15
  · subst chunk
    exact RowCoverageParts.frame03_chunk16
  · subst chunk
    exact RowCoverageParts.frame03_chunk17
  · subst chunk
    exact RowCoverageParts.frame03_chunk18

theorem frame_04 : RowCoverage.frameShape 4 = true := by
  apply RowCoverage.of_chunks 4 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 35 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 ∨ chunk = 10 ∨ chunk = 11 ∨ chunk = 12 ∨ chunk = 13 ∨ chunk = 14 ∨ chunk = 15 ∨ chunk = 16 ∨ chunk = 17 ∨ chunk = 18 ∨ chunk = 19 ∨ chunk = 20 ∨ chunk = 21 ∨ chunk = 22 ∨ chunk = 23 ∨ chunk = 24 ∨ chunk = 25 ∨ chunk = 26 ∨ chunk = 27 ∨ chunk = 28 ∨ chunk = 29 ∨ chunk = 30 ∨ chunk = 31 ∨ chunk = 32 ∨ chunk = 33 ∨ chunk = 34 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24 | h25 | h26 | h27 | h28 | h29 | h30 | h31 | h32 | h33 | h34
  · subst chunk
    exact RowCoverageParts.frame04_chunk00
  · subst chunk
    exact RowCoverageParts.frame04_chunk01
  · subst chunk
    exact RowCoverageParts.frame04_chunk02
  · subst chunk
    exact RowCoverageParts.frame04_chunk03
  · subst chunk
    exact RowCoverageParts.frame04_chunk04
  · subst chunk
    exact RowCoverageParts.frame04_chunk05
  · subst chunk
    exact RowCoverageParts.frame04_chunk06
  · subst chunk
    exact RowCoverageParts.frame04_chunk07
  · subst chunk
    exact RowCoverageParts.frame04_chunk08
  · subst chunk
    exact RowCoverageParts.frame04_chunk09
  · subst chunk
    exact RowCoverageParts.frame04_chunk10
  · subst chunk
    exact RowCoverageParts.frame04_chunk11
  · subst chunk
    exact RowCoverageParts.frame04_chunk12
  · subst chunk
    exact RowCoverageParts.frame04_chunk13
  · subst chunk
    exact RowCoverageParts.frame04_chunk14
  · subst chunk
    exact RowCoverageParts.frame04_chunk15
  · subst chunk
    exact RowCoverageParts.frame04_chunk16
  · subst chunk
    exact RowCoverageParts.frame04_chunk17
  · subst chunk
    exact RowCoverageParts.frame04_chunk18
  · subst chunk
    exact RowCoverageParts.frame04_chunk19
  · subst chunk
    exact RowCoverageParts.frame04_chunk20
  · subst chunk
    exact RowCoverageParts.frame04_chunk21
  · subst chunk
    exact RowCoverageParts.frame04_chunk22
  · subst chunk
    exact RowCoverageParts.frame04_chunk23
  · subst chunk
    exact RowCoverageParts.frame04_chunk24
  · subst chunk
    exact RowCoverageParts.frame04_chunk25
  · subst chunk
    exact RowCoverageParts.frame04_chunk26
  · subst chunk
    exact RowCoverageParts.frame04_chunk27
  · subst chunk
    exact RowCoverageParts.frame04_chunk28
  · subst chunk
    exact RowCoverageParts.frame04_chunk29
  · subst chunk
    exact RowCoverageParts.frame04_chunk30
  · subst chunk
    exact RowCoverageParts.frame04_chunk31
  · subst chunk
    exact RowCoverageParts.frame04_chunk32
  · subst chunk
    exact RowCoverageParts.frame04_chunk33
  · subst chunk
    exact RowCoverageParts.frame04_chunk34

theorem frame_05 : RowCoverage.frameShape 5 = true := by
  apply RowCoverage.of_chunks 5 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame05_chunk00

theorem frame_06 : RowCoverage.frameShape 6 = true := by
  apply RowCoverage.of_chunks 6 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 19 := bound
  have choices : chunk = 0 ∨ chunk = 1 ∨ chunk = 2 ∨ chunk = 3 ∨ chunk = 4 ∨ chunk = 5 ∨ chunk = 6 ∨ chunk = 7 ∨ chunk = 8 ∨ chunk = 9 ∨ chunk = 10 ∨ chunk = 11 ∨ chunk = 12 ∨ chunk = 13 ∨ chunk = 14 ∨ chunk = 15 ∨ chunk = 16 ∨ chunk = 17 ∨ chunk = 18 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18
  · subst chunk
    exact RowCoverageParts.frame06_chunk00
  · subst chunk
    exact RowCoverageParts.frame06_chunk01
  · subst chunk
    exact RowCoverageParts.frame06_chunk02
  · subst chunk
    exact RowCoverageParts.frame06_chunk03
  · subst chunk
    exact RowCoverageParts.frame06_chunk04
  · subst chunk
    exact RowCoverageParts.frame06_chunk05
  · subst chunk
    exact RowCoverageParts.frame06_chunk06
  · subst chunk
    exact RowCoverageParts.frame06_chunk07
  · subst chunk
    exact RowCoverageParts.frame06_chunk08
  · subst chunk
    exact RowCoverageParts.frame06_chunk09
  · subst chunk
    exact RowCoverageParts.frame06_chunk10
  · subst chunk
    exact RowCoverageParts.frame06_chunk11
  · subst chunk
    exact RowCoverageParts.frame06_chunk12
  · subst chunk
    exact RowCoverageParts.frame06_chunk13
  · subst chunk
    exact RowCoverageParts.frame06_chunk14
  · subst chunk
    exact RowCoverageParts.frame06_chunk15
  · subst chunk
    exact RowCoverageParts.frame06_chunk16
  · subst chunk
    exact RowCoverageParts.frame06_chunk17
  · subst chunk
    exact RowCoverageParts.frame06_chunk18

theorem frame_07 : RowCoverage.frameShape 7 = true := by
  apply RowCoverage.of_chunks 7 (by decide +kernel)
  intro chunk bound
  have actual : chunk < 1 := bound
  have same : chunk = 0 := by omega
  subst chunk
  exact RowCoverageParts.frame07_chunk00

end SClean.RowCoverageFacts
