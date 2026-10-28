import SClean.BlockFacts14
import SClean.FlowFacts14
import SClean.BlockCount

namespace SClean.CertificateChecks14
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[224+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts14.block0224
    | exact BlockFacts14.block0225
    | exact BlockFacts14.block0226
    | exact BlockFacts14.block0227
    | exact BlockFacts14.block0228
    | exact BlockFacts14.block0229
    | exact BlockFacts14.block0230
    | exact BlockFacts14.block0231
    | exact BlockFacts14.block0232
    | exact BlockFacts14.block0233
    | exact BlockFacts14.block0234
    | exact BlockFacts14.block0235
    | exact BlockFacts14.block0236
    | exact BlockFacts14.block0237
    | exact BlockFacts14.block0238
    | exact BlockFacts14.block0239

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[224+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts14.block0224
    | exact FlowFacts14.block0225
    | exact FlowFacts14.block0226
    | exact FlowFacts14.block0227
    | exact FlowFacts14.block0228
    | exact FlowFacts14.block0229
    | exact FlowFacts14.block0230
    | exact FlowFacts14.block0231
    | exact FlowFacts14.block0232
    | exact FlowFacts14.block0233
    | exact FlowFacts14.block0234
    | exact FlowFacts14.block0235
    | exact FlowFacts14.block0236
    | exact FlowFacts14.block0237
    | exact FlowFacts14.block0238
    | exact FlowFacts14.block0239

end SClean.CertificateChecks14
