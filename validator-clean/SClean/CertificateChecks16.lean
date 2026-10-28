import SClean.BlockFacts16
import SClean.FlowFacts16
import SClean.BlockCount

namespace SClean.CertificateChecks16
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[256+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts16.block0256
    | exact BlockFacts16.block0257
    | exact BlockFacts16.block0258
    | exact BlockFacts16.block0259
    | exact BlockFacts16.block0260
    | exact BlockFacts16.block0261
    | exact BlockFacts16.block0262
    | exact BlockFacts16.block0263
    | exact BlockFacts16.block0264
    | exact BlockFacts16.block0265
    | exact BlockFacts16.block0266
    | exact BlockFacts16.block0267
    | exact BlockFacts16.block0268
    | exact BlockFacts16.block0269
    | exact BlockFacts16.block0270
    | exact BlockFacts16.block0271

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[256+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts16.block0256
    | exact FlowFacts16.block0257
    | exact FlowFacts16.block0258
    | exact FlowFacts16.block0259
    | exact FlowFacts16.block0260
    | exact FlowFacts16.block0261
    | exact FlowFacts16.block0262
    | exact FlowFacts16.block0263
    | exact FlowFacts16.block0264
    | exact FlowFacts16.block0265
    | exact FlowFacts16.block0266
    | exact FlowFacts16.block0267
    | exact FlowFacts16.block0268
    | exact FlowFacts16.block0269
    | exact FlowFacts16.block0270
    | exact FlowFacts16.block0271

end SClean.CertificateChecks16
