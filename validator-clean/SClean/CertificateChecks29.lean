import SClean.BlockFacts29
import SClean.FlowFacts29
import SClean.BlockCount

namespace SClean.CertificateChecks29
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[464+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts29.block0464
    | exact BlockFacts29.block0465
    | exact BlockFacts29.block0466
    | exact BlockFacts29.block0467
    | exact BlockFacts29.block0468
    | exact BlockFacts29.block0469
    | exact BlockFacts29.block0470
    | exact BlockFacts29.block0471
    | exact BlockFacts29.block0472
    | exact BlockFacts29.block0473
    | exact BlockFacts29.block0474
    | exact BlockFacts29.block0475
    | exact BlockFacts29.block0476
    | exact BlockFacts29.block0477
    | exact BlockFacts29.block0478
    | exact BlockFacts29.block0479

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[464+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts29.block0464
    | exact FlowFacts29.block0465
    | exact FlowFacts29.block0466
    | exact FlowFacts29.block0467
    | exact FlowFacts29.block0468
    | exact FlowFacts29.block0469
    | exact FlowFacts29.block0470
    | exact FlowFacts29.block0471
    | exact FlowFacts29.block0472
    | exact FlowFacts29.block0473
    | exact FlowFacts29.block0474
    | exact FlowFacts29.block0475
    | exact FlowFacts29.block0476
    | exact FlowFacts29.block0477
    | exact FlowFacts29.block0478
    | exact FlowFacts29.block0479

end SClean.CertificateChecks29
