import SClean.BlockFacts21
import SClean.FlowFacts21
import SClean.BlockCount

namespace SClean.CertificateChecks21
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[336+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts21.block0336
    | exact BlockFacts21.block0337
    | exact BlockFacts21.block0338
    | exact BlockFacts21.block0339
    | exact BlockFacts21.block0340
    | exact BlockFacts21.block0341
    | exact BlockFacts21.block0342
    | exact BlockFacts21.block0343
    | exact BlockFacts21.block0344
    | exact BlockFacts21.block0345
    | exact BlockFacts21.block0346
    | exact BlockFacts21.block0347
    | exact BlockFacts21.block0348
    | exact BlockFacts21.block0349
    | exact BlockFacts21.block0350
    | exact BlockFacts21.block0351

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[336+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts21.block0336
    | exact FlowFacts21.block0337
    | exact FlowFacts21.block0338
    | exact FlowFacts21.block0339
    | exact FlowFacts21.block0340
    | exact FlowFacts21.block0341
    | exact FlowFacts21.block0342
    | exact FlowFacts21.block0343
    | exact FlowFacts21.block0344
    | exact FlowFacts21.block0345
    | exact FlowFacts21.block0346
    | exact FlowFacts21.block0347
    | exact FlowFacts21.block0348
    | exact FlowFacts21.block0349
    | exact FlowFacts21.block0350
    | exact FlowFacts21.block0351

end SClean.CertificateChecks21
