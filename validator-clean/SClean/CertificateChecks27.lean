import SClean.BlockFacts27
import SClean.FlowFacts27
import SClean.BlockCount

namespace SClean.CertificateChecks27
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[432+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts27.block0432
    | exact BlockFacts27.block0433
    | exact BlockFacts27.block0434
    | exact BlockFacts27.block0435
    | exact BlockFacts27.block0436
    | exact BlockFacts27.block0437
    | exact BlockFacts27.block0438
    | exact BlockFacts27.block0439
    | exact BlockFacts27.block0440
    | exact BlockFacts27.block0441
    | exact BlockFacts27.block0442
    | exact BlockFacts27.block0443
    | exact BlockFacts27.block0444
    | exact BlockFacts27.block0445
    | exact BlockFacts27.block0446
    | exact BlockFacts27.block0447

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[432+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts27.block0432
    | exact FlowFacts27.block0433
    | exact FlowFacts27.block0434
    | exact FlowFacts27.block0435
    | exact FlowFacts27.block0436
    | exact FlowFacts27.block0437
    | exact FlowFacts27.block0438
    | exact FlowFacts27.block0439
    | exact FlowFacts27.block0440
    | exact FlowFacts27.block0441
    | exact FlowFacts27.block0442
    | exact FlowFacts27.block0443
    | exact FlowFacts27.block0444
    | exact FlowFacts27.block0445
    | exact FlowFacts27.block0446
    | exact FlowFacts27.block0447

end SClean.CertificateChecks27
