import SClean.BlockFacts22
import SClean.FlowFacts22
import SClean.BlockCount

namespace SClean.CertificateChecks22
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[352+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts22.block0352
    | exact BlockFacts22.block0353
    | exact BlockFacts22.block0354
    | exact BlockFacts22.block0355
    | exact BlockFacts22.block0356
    | exact BlockFacts22.block0357
    | exact BlockFacts22.block0358
    | exact BlockFacts22.block0359
    | exact BlockFacts22.block0360
    | exact BlockFacts22.block0361
    | exact BlockFacts22.block0362
    | exact BlockFacts22.block0363
    | exact BlockFacts22.block0364
    | exact BlockFacts22.block0365
    | exact BlockFacts22.block0366
    | exact BlockFacts22.block0367

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[352+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts22.block0352
    | exact FlowFacts22.block0353
    | exact FlowFacts22.block0354
    | exact FlowFacts22.block0355
    | exact FlowFacts22.block0356
    | exact FlowFacts22.block0357
    | exact FlowFacts22.block0358
    | exact FlowFacts22.block0359
    | exact FlowFacts22.block0360
    | exact FlowFacts22.block0361
    | exact FlowFacts22.block0362
    | exact FlowFacts22.block0363
    | exact FlowFacts22.block0364
    | exact FlowFacts22.block0365
    | exact FlowFacts22.block0366
    | exact FlowFacts22.block0367

end SClean.CertificateChecks22
