import SClean.BlockFacts28
import SClean.FlowFacts28
import SClean.BlockCount

namespace SClean.CertificateChecks28
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[448+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts28.block0448
    | exact BlockFacts28.block0449
    | exact BlockFacts28.block0450
    | exact BlockFacts28.block0451
    | exact BlockFacts28.block0452
    | exact BlockFacts28.block0453
    | exact BlockFacts28.block0454
    | exact BlockFacts28.block0455
    | exact BlockFacts28.block0456
    | exact BlockFacts28.block0457
    | exact BlockFacts28.block0458
    | exact BlockFacts28.block0459
    | exact BlockFacts28.block0460
    | exact BlockFacts28.block0461
    | exact BlockFacts28.block0462
    | exact BlockFacts28.block0463

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[448+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts28.block0448
    | exact FlowFacts28.block0449
    | exact FlowFacts28.block0450
    | exact FlowFacts28.block0451
    | exact FlowFacts28.block0452
    | exact FlowFacts28.block0453
    | exact FlowFacts28.block0454
    | exact FlowFacts28.block0455
    | exact FlowFacts28.block0456
    | exact FlowFacts28.block0457
    | exact FlowFacts28.block0458
    | exact FlowFacts28.block0459
    | exact FlowFacts28.block0460
    | exact FlowFacts28.block0461
    | exact FlowFacts28.block0462
    | exact FlowFacts28.block0463

end SClean.CertificateChecks28
