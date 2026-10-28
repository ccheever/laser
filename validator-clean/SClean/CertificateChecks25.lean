import SClean.BlockFacts25
import SClean.FlowFacts25
import SClean.BlockCount

namespace SClean.CertificateChecks25
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[400+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts25.block0400
    | exact BlockFacts25.block0401
    | exact BlockFacts25.block0402
    | exact BlockFacts25.block0403
    | exact BlockFacts25.block0404
    | exact BlockFacts25.block0405
    | exact BlockFacts25.block0406
    | exact BlockFacts25.block0407
    | exact BlockFacts25.block0408
    | exact BlockFacts25.block0409
    | exact BlockFacts25.block0410
    | exact BlockFacts25.block0411
    | exact BlockFacts25.block0412
    | exact BlockFacts25.block0413
    | exact BlockFacts25.block0414
    | exact BlockFacts25.block0415

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[400+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts25.block0400
    | exact FlowFacts25.block0401
    | exact FlowFacts25.block0402
    | exact FlowFacts25.block0403
    | exact FlowFacts25.block0404
    | exact FlowFacts25.block0405
    | exact FlowFacts25.block0406
    | exact FlowFacts25.block0407
    | exact FlowFacts25.block0408
    | exact FlowFacts25.block0409
    | exact FlowFacts25.block0410
    | exact FlowFacts25.block0411
    | exact FlowFacts25.block0412
    | exact FlowFacts25.block0413
    | exact FlowFacts25.block0414
    | exact FlowFacts25.block0415

end SClean.CertificateChecks25
