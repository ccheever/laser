import SClean.BlockFacts40
import SClean.FlowFacts40
import SClean.BlockCount

namespace SClean.CertificateChecks40
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[640+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts40.block0640
    | exact BlockFacts40.block0641
    | exact BlockFacts40.block0642
    | exact BlockFacts40.block0643
    | exact BlockFacts40.block0644
    | exact BlockFacts40.block0645
    | exact BlockFacts40.block0646
    | exact BlockFacts40.block0647
    | exact BlockFacts40.block0648
    | exact BlockFacts40.block0649
    | exact BlockFacts40.block0650
    | exact BlockFacts40.block0651
    | exact BlockFacts40.block0652
    | exact BlockFacts40.block0653
    | exact BlockFacts40.block0654
    | exact BlockFacts40.block0655

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[640+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts40.block0640
    | exact FlowFacts40.block0641
    | exact FlowFacts40.block0642
    | exact FlowFacts40.block0643
    | exact FlowFacts40.block0644
    | exact FlowFacts40.block0645
    | exact FlowFacts40.block0646
    | exact FlowFacts40.block0647
    | exact FlowFacts40.block0648
    | exact FlowFacts40.block0649
    | exact FlowFacts40.block0650
    | exact FlowFacts40.block0651
    | exact FlowFacts40.block0652
    | exact FlowFacts40.block0653
    | exact FlowFacts40.block0654
    | exact FlowFacts40.block0655

end SClean.CertificateChecks40
