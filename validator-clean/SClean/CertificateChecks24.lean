import SClean.BlockFacts24
import SClean.FlowFacts24
import SClean.BlockCount

namespace SClean.CertificateChecks24
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[384+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts24.block0384
    | exact BlockFacts24.block0385
    | exact BlockFacts24.block0386
    | exact BlockFacts24.block0387
    | exact BlockFacts24.block0388
    | exact BlockFacts24.block0389
    | exact BlockFacts24.block0390
    | exact BlockFacts24.block0391
    | exact BlockFacts24.block0392
    | exact BlockFacts24.block0393
    | exact BlockFacts24.block0394
    | exact BlockFacts24.block0395
    | exact BlockFacts24.block0396
    | exact BlockFacts24.block0397
    | exact BlockFacts24.block0398
    | exact BlockFacts24.block0399

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[384+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts24.block0384
    | exact FlowFacts24.block0385
    | exact FlowFacts24.block0386
    | exact FlowFacts24.block0387
    | exact FlowFacts24.block0388
    | exact FlowFacts24.block0389
    | exact FlowFacts24.block0390
    | exact FlowFacts24.block0391
    | exact FlowFacts24.block0392
    | exact FlowFacts24.block0393
    | exact FlowFacts24.block0394
    | exact FlowFacts24.block0395
    | exact FlowFacts24.block0396
    | exact FlowFacts24.block0397
    | exact FlowFacts24.block0398
    | exact FlowFacts24.block0399

end SClean.CertificateChecks24
