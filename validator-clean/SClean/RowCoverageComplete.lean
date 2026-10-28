import SClean.RowCoverageFacts00
import SClean.RowCoverageFacts01
import SClean.RowCoverageFacts02

namespace SClean.RowCoverageComplete
-- @ref LLP 0002.003#34-producers — total checked coverage of every source frame coordinate.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal

theorem checked (context : Nat) (bound : context < Demand.proposal.frames.size) : RowCoverage.frameShape context = true := by
  rw [RowCoverage.count] at bound
  have choices : context = 0 ∨ context = 1 ∨ context = 2 ∨ context = 3 ∨ context = 4 ∨ context = 5 ∨ context = 6 ∨ context = 7 ∨ context = 8 ∨ context = 9 ∨ context = 10 ∨ context = 11 ∨ context = 12 ∨ context = 13 ∨ context = 14 ∨ context = 15 ∨ context = 16 ∨ context = 17 ∨ context = 18 ∨ context = 19 ∨ context = 20 ∨ context = 21 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21
  · subst context
    exact RowCoverageFacts.frame_00
  · subst context
    exact RowCoverageFacts.frame_01
  · subst context
    exact RowCoverageFacts.frame_02
  · subst context
    exact RowCoverageFacts.frame_03
  · subst context
    exact RowCoverageFacts.frame_04
  · subst context
    exact RowCoverageFacts.frame_05
  · subst context
    exact RowCoverageFacts.frame_06
  · subst context
    exact RowCoverageFacts.frame_07
  · subst context
    exact RowCoverageFacts.frame_08
  · subst context
    exact RowCoverageFacts.frame_09
  · subst context
    exact RowCoverageFacts.frame_10
  · subst context
    exact RowCoverageFacts.frame_11
  · subst context
    exact RowCoverageFacts.frame_12
  · subst context
    exact RowCoverageFacts.frame_13
  · subst context
    exact RowCoverageFacts.frame_14
  · subst context
    exact RowCoverageFacts.frame_15
  · subst context
    exact RowCoverageFacts.frame_16
  · subst context
    exact RowCoverageFacts.frame_17
  · subst context
    exact RowCoverageFacts.frame_18
  · subst context
    exact RowCoverageFacts.frame_19
  · subst context
    exact RowCoverageFacts.frame_20
  · subst context
    exact RowCoverageFacts.frame_21

#print axioms checked
end SClean.RowCoverageComplete
