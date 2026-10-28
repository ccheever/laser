import SClean.BlockFacts46
import SClean.FlowFacts46
import SClean.BlockCount

namespace SClean.CertificateChecks46
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[736+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts46.block0736
    | exact BlockFacts46.block0737
    | exact BlockFacts46.block0738
    | exact BlockFacts46.block0739
    | exact BlockFacts46.block0740
    | exact BlockFacts46.block0741
    | exact BlockFacts46.block0742
    | exact BlockFacts46.block0743
    | exact BlockFacts46.block0744
    | exact BlockFacts46.block0745
    | exact BlockFacts46.block0746
    | exact BlockFacts46.block0747
    | exact BlockFacts46.block0748
    | exact BlockFacts46.block0749
    | exact BlockFacts46.block0750
    | exact BlockFacts46.block0751

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[736+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts46.block0736
    | exact FlowFacts46.block0737
    | exact FlowFacts46.block0738
    | exact FlowFacts46.block0739
    | exact FlowFacts46.block0740
    | exact FlowFacts46.block0741
    | exact FlowFacts46.block0742
    | exact FlowFacts46.block0743
    | exact FlowFacts46.block0744
    | exact FlowFacts46.block0745
    | exact FlowFacts46.block0746
    | exact FlowFacts46.block0747
    | exact FlowFacts46.block0748
    | exact FlowFacts46.block0749
    | exact FlowFacts46.block0750
    | exact FlowFacts46.block0751

end SClean.CertificateChecks46
