import SClean.BlockFacts13
import SClean.FlowFacts13
import SClean.BlockCount

namespace SClean.CertificateChecks13
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[208+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts13.block0208
    | exact BlockFacts13.block0209
    | exact BlockFacts13.block0210
    | exact BlockFacts13.block0211
    | exact BlockFacts13.block0212
    | exact BlockFacts13.block0213
    | exact BlockFacts13.block0214
    | exact BlockFacts13.block0215
    | exact BlockFacts13.block0216
    | exact BlockFacts13.block0217
    | exact BlockFacts13.block0218
    | exact BlockFacts13.block0219
    | exact BlockFacts13.block0220
    | exact BlockFacts13.block0221
    | exact BlockFacts13.block0222
    | exact BlockFacts13.block0223

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[208+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts13.block0208
    | exact FlowFacts13.block0209
    | exact FlowFacts13.block0210
    | exact FlowFacts13.block0211
    | exact FlowFacts13.block0212
    | exact FlowFacts13.block0213
    | exact FlowFacts13.block0214
    | exact FlowFacts13.block0215
    | exact FlowFacts13.block0216
    | exact FlowFacts13.block0217
    | exact FlowFacts13.block0218
    | exact FlowFacts13.block0219
    | exact FlowFacts13.block0220
    | exact FlowFacts13.block0221
    | exact FlowFacts13.block0222
    | exact FlowFacts13.block0223

end SClean.CertificateChecks13
