import SClean.BlockFacts31
import SClean.FlowFacts31
import SClean.BlockCount

namespace SClean.CertificateChecks31
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[496+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts31.block0496
    | exact BlockFacts31.block0497
    | exact BlockFacts31.block0498
    | exact BlockFacts31.block0499
    | exact BlockFacts31.block0500
    | exact BlockFacts31.block0501
    | exact BlockFacts31.block0502
    | exact BlockFacts31.block0503
    | exact BlockFacts31.block0504
    | exact BlockFacts31.block0505
    | exact BlockFacts31.block0506
    | exact BlockFacts31.block0507
    | exact BlockFacts31.block0508
    | exact BlockFacts31.block0509
    | exact BlockFacts31.block0510
    | exact BlockFacts31.block0511

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[496+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts31.block0496
    | exact FlowFacts31.block0497
    | exact FlowFacts31.block0498
    | exact FlowFacts31.block0499
    | exact FlowFacts31.block0500
    | exact FlowFacts31.block0501
    | exact FlowFacts31.block0502
    | exact FlowFacts31.block0503
    | exact FlowFacts31.block0504
    | exact FlowFacts31.block0505
    | exact FlowFacts31.block0506
    | exact FlowFacts31.block0507
    | exact FlowFacts31.block0508
    | exact FlowFacts31.block0509
    | exact FlowFacts31.block0510
    | exact FlowFacts31.block0511

end SClean.CertificateChecks31
