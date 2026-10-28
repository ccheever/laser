import SClean.BlockFacts18
import SClean.FlowFacts18
import SClean.BlockCount

namespace SClean.CertificateChecks18
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[288+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts18.block0288
    | exact BlockFacts18.block0289
    | exact BlockFacts18.block0290
    | exact BlockFacts18.block0291
    | exact BlockFacts18.block0292
    | exact BlockFacts18.block0293
    | exact BlockFacts18.block0294
    | exact BlockFacts18.block0295
    | exact BlockFacts18.block0296
    | exact BlockFacts18.block0297
    | exact BlockFacts18.block0298
    | exact BlockFacts18.block0299
    | exact BlockFacts18.block0300
    | exact BlockFacts18.block0301
    | exact BlockFacts18.block0302
    | exact BlockFacts18.block0303

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[288+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts18.block0288
    | exact FlowFacts18.block0289
    | exact FlowFacts18.block0290
    | exact FlowFacts18.block0291
    | exact FlowFacts18.block0292
    | exact FlowFacts18.block0293
    | exact FlowFacts18.block0294
    | exact FlowFacts18.block0295
    | exact FlowFacts18.block0296
    | exact FlowFacts18.block0297
    | exact FlowFacts18.block0298
    | exact FlowFacts18.block0299
    | exact FlowFacts18.block0300
    | exact FlowFacts18.block0301
    | exact FlowFacts18.block0302
    | exact FlowFacts18.block0303

end SClean.CertificateChecks18
