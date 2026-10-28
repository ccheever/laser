import SClean.BlockFacts26
import SClean.FlowFacts26
import SClean.BlockCount

namespace SClean.CertificateChecks26
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[416+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts26.block0416
    | exact BlockFacts26.block0417
    | exact BlockFacts26.block0418
    | exact BlockFacts26.block0419
    | exact BlockFacts26.block0420
    | exact BlockFacts26.block0421
    | exact BlockFacts26.block0422
    | exact BlockFacts26.block0423
    | exact BlockFacts26.block0424
    | exact BlockFacts26.block0425
    | exact BlockFacts26.block0426
    | exact BlockFacts26.block0427
    | exact BlockFacts26.block0428
    | exact BlockFacts26.block0429
    | exact BlockFacts26.block0430
    | exact BlockFacts26.block0431

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[416+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts26.block0416
    | exact FlowFacts26.block0417
    | exact FlowFacts26.block0418
    | exact FlowFacts26.block0419
    | exact FlowFacts26.block0420
    | exact FlowFacts26.block0421
    | exact FlowFacts26.block0422
    | exact FlowFacts26.block0423
    | exact FlowFacts26.block0424
    | exact FlowFacts26.block0425
    | exact FlowFacts26.block0426
    | exact FlowFacts26.block0427
    | exact FlowFacts26.block0428
    | exact FlowFacts26.block0429
    | exact FlowFacts26.block0430
    | exact FlowFacts26.block0431

end SClean.CertificateChecks26
