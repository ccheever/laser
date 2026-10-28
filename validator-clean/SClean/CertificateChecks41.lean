import SClean.BlockFacts41
import SClean.FlowFacts41
import SClean.BlockCount

namespace SClean.CertificateChecks41
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[656+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts41.block0656
    | exact BlockFacts41.block0657
    | exact BlockFacts41.block0658
    | exact BlockFacts41.block0659
    | exact BlockFacts41.block0660
    | exact BlockFacts41.block0661
    | exact BlockFacts41.block0662
    | exact BlockFacts41.block0663
    | exact BlockFacts41.block0664
    | exact BlockFacts41.block0665
    | exact BlockFacts41.block0666
    | exact BlockFacts41.block0667
    | exact BlockFacts41.block0668
    | exact BlockFacts41.block0669
    | exact BlockFacts41.block0670
    | exact BlockFacts41.block0671

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[656+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts41.block0656
    | exact FlowFacts41.block0657
    | exact FlowFacts41.block0658
    | exact FlowFacts41.block0659
    | exact FlowFacts41.block0660
    | exact FlowFacts41.block0661
    | exact FlowFacts41.block0662
    | exact FlowFacts41.block0663
    | exact FlowFacts41.block0664
    | exact FlowFacts41.block0665
    | exact FlowFacts41.block0666
    | exact FlowFacts41.block0667
    | exact FlowFacts41.block0668
    | exact FlowFacts41.block0669
    | exact FlowFacts41.block0670
    | exact FlowFacts41.block0671

end SClean.CertificateChecks41
