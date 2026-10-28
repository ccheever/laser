import SClean.BlockFacts12
import SClean.FlowFacts12
import SClean.BlockCount

namespace SClean.CertificateChecks12
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[192+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts12.block0192
    | exact BlockFacts12.block0193
    | exact BlockFacts12.block0194
    | exact BlockFacts12.block0195
    | exact BlockFacts12.block0196
    | exact BlockFacts12.block0197
    | exact BlockFacts12.block0198
    | exact BlockFacts12.block0199
    | exact BlockFacts12.block0200
    | exact BlockFacts12.block0201
    | exact BlockFacts12.block0202
    | exact BlockFacts12.block0203
    | exact BlockFacts12.block0204
    | exact BlockFacts12.block0205
    | exact BlockFacts12.block0206
    | exact BlockFacts12.block0207

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[192+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts12.block0192
    | exact FlowFacts12.block0193
    | exact FlowFacts12.block0194
    | exact FlowFacts12.block0195
    | exact FlowFacts12.block0196
    | exact FlowFacts12.block0197
    | exact FlowFacts12.block0198
    | exact FlowFacts12.block0199
    | exact FlowFacts12.block0200
    | exact FlowFacts12.block0201
    | exact FlowFacts12.block0202
    | exact FlowFacts12.block0203
    | exact FlowFacts12.block0204
    | exact FlowFacts12.block0205
    | exact FlowFacts12.block0206
    | exact FlowFacts12.block0207

end SClean.CertificateChecks12
