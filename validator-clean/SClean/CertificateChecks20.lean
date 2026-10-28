import SClean.BlockFacts20
import SClean.FlowFacts20
import SClean.BlockCount

namespace SClean.CertificateChecks20
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[320+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts20.block0320
    | exact BlockFacts20.block0321
    | exact BlockFacts20.block0322
    | exact BlockFacts20.block0323
    | exact BlockFacts20.block0324
    | exact BlockFacts20.block0325
    | exact BlockFacts20.block0326
    | exact BlockFacts20.block0327
    | exact BlockFacts20.block0328
    | exact BlockFacts20.block0329
    | exact BlockFacts20.block0330
    | exact BlockFacts20.block0331
    | exact BlockFacts20.block0332
    | exact BlockFacts20.block0333
    | exact BlockFacts20.block0334
    | exact BlockFacts20.block0335

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[320+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts20.block0320
    | exact FlowFacts20.block0321
    | exact FlowFacts20.block0322
    | exact FlowFacts20.block0323
    | exact FlowFacts20.block0324
    | exact FlowFacts20.block0325
    | exact FlowFacts20.block0326
    | exact FlowFacts20.block0327
    | exact FlowFacts20.block0328
    | exact FlowFacts20.block0329
    | exact FlowFacts20.block0330
    | exact FlowFacts20.block0331
    | exact FlowFacts20.block0332
    | exact FlowFacts20.block0333
    | exact FlowFacts20.block0334
    | exact FlowFacts20.block0335

end SClean.CertificateChecks20
