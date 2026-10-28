import SClean.BlockFacts23
import SClean.FlowFacts23
import SClean.BlockCount

namespace SClean.CertificateChecks23
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[368+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts23.block0368
    | exact BlockFacts23.block0369
    | exact BlockFacts23.block0370
    | exact BlockFacts23.block0371
    | exact BlockFacts23.block0372
    | exact BlockFacts23.block0373
    | exact BlockFacts23.block0374
    | exact BlockFacts23.block0375
    | exact BlockFacts23.block0376
    | exact BlockFacts23.block0377
    | exact BlockFacts23.block0378
    | exact BlockFacts23.block0379
    | exact BlockFacts23.block0380
    | exact BlockFacts23.block0381
    | exact BlockFacts23.block0382
    | exact BlockFacts23.block0383

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[368+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts23.block0368
    | exact FlowFacts23.block0369
    | exact FlowFacts23.block0370
    | exact FlowFacts23.block0371
    | exact FlowFacts23.block0372
    | exact FlowFacts23.block0373
    | exact FlowFacts23.block0374
    | exact FlowFacts23.block0375
    | exact FlowFacts23.block0376
    | exact FlowFacts23.block0377
    | exact FlowFacts23.block0378
    | exact FlowFacts23.block0379
    | exact FlowFacts23.block0380
    | exact FlowFacts23.block0381
    | exact FlowFacts23.block0382
    | exact FlowFacts23.block0383

end SClean.CertificateChecks23
