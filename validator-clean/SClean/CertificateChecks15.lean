import SClean.BlockFacts15
import SClean.FlowFacts15
import SClean.BlockCount

namespace SClean.CertificateChecks15
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[240+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts15.block0240
    | exact BlockFacts15.block0241
    | exact BlockFacts15.block0242
    | exact BlockFacts15.block0243
    | exact BlockFacts15.block0244
    | exact BlockFacts15.block0245
    | exact BlockFacts15.block0246
    | exact BlockFacts15.block0247
    | exact BlockFacts15.block0248
    | exact BlockFacts15.block0249
    | exact BlockFacts15.block0250
    | exact BlockFacts15.block0251
    | exact BlockFacts15.block0252
    | exact BlockFacts15.block0253
    | exact BlockFacts15.block0254
    | exact BlockFacts15.block0255

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[240+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts15.block0240
    | exact FlowFacts15.block0241
    | exact FlowFacts15.block0242
    | exact FlowFacts15.block0243
    | exact FlowFacts15.block0244
    | exact FlowFacts15.block0245
    | exact FlowFacts15.block0246
    | exact FlowFacts15.block0247
    | exact FlowFacts15.block0248
    | exact FlowFacts15.block0249
    | exact FlowFacts15.block0250
    | exact FlowFacts15.block0251
    | exact FlowFacts15.block0252
    | exact FlowFacts15.block0253
    | exact FlowFacts15.block0254
    | exact FlowFacts15.block0255

end SClean.CertificateChecks15
