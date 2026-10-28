import SClean.BlockFacts19
import SClean.FlowFacts19
import SClean.BlockCount

namespace SClean.CertificateChecks19
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[304+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts19.block0304
    | exact BlockFacts19.block0305
    | exact BlockFacts19.block0306
    | exact BlockFacts19.block0307
    | exact BlockFacts19.block0308
    | exact BlockFacts19.block0309
    | exact BlockFacts19.block0310
    | exact BlockFacts19.block0311
    | exact BlockFacts19.block0312
    | exact BlockFacts19.block0313
    | exact BlockFacts19.block0314
    | exact BlockFacts19.block0315
    | exact BlockFacts19.block0316
    | exact BlockFacts19.block0317
    | exact BlockFacts19.block0318
    | exact BlockFacts19.block0319

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[304+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts19.block0304
    | exact FlowFacts19.block0305
    | exact FlowFacts19.block0306
    | exact FlowFacts19.block0307
    | exact FlowFacts19.block0308
    | exact FlowFacts19.block0309
    | exact FlowFacts19.block0310
    | exact FlowFacts19.block0311
    | exact FlowFacts19.block0312
    | exact FlowFacts19.block0313
    | exact FlowFacts19.block0314
    | exact FlowFacts19.block0315
    | exact FlowFacts19.block0316
    | exact FlowFacts19.block0317
    | exact FlowFacts19.block0318
    | exact FlowFacts19.block0319

end SClean.CertificateChecks19
