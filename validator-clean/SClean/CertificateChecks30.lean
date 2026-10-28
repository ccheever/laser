import SClean.BlockFacts30
import SClean.FlowFacts30
import SClean.BlockCount

namespace SClean.CertificateChecks30
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[480+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts30.block0480
    | exact BlockFacts30.block0481
    | exact BlockFacts30.block0482
    | exact BlockFacts30.block0483
    | exact BlockFacts30.block0484
    | exact BlockFacts30.block0485
    | exact BlockFacts30.block0486
    | exact BlockFacts30.block0487
    | exact BlockFacts30.block0488
    | exact BlockFacts30.block0489
    | exact BlockFacts30.block0490
    | exact BlockFacts30.block0491
    | exact BlockFacts30.block0492
    | exact BlockFacts30.block0493
    | exact BlockFacts30.block0494
    | exact BlockFacts30.block0495

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[480+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts30.block0480
    | exact FlowFacts30.block0481
    | exact FlowFacts30.block0482
    | exact FlowFacts30.block0483
    | exact FlowFacts30.block0484
    | exact FlowFacts30.block0485
    | exact FlowFacts30.block0486
    | exact FlowFacts30.block0487
    | exact FlowFacts30.block0488
    | exact FlowFacts30.block0489
    | exact FlowFacts30.block0490
    | exact FlowFacts30.block0491
    | exact FlowFacts30.block0492
    | exact FlowFacts30.block0493
    | exact FlowFacts30.block0494
    | exact FlowFacts30.block0495

end SClean.CertificateChecks30
