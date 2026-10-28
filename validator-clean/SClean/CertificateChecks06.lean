import SClean.BlockFacts06
import SClean.FlowFacts06
import SClean.BlockCount

namespace SClean.CertificateChecks06
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[96+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts06.block0096
    | exact BlockFacts06.block0097
    | exact BlockFacts06.block0098
    | exact BlockFacts06.block0099
    | exact BlockFacts06.block0100
    | exact BlockFacts06.block0101
    | exact BlockFacts06.block0102
    | exact BlockFacts06.block0103
    | exact BlockFacts06.block0104
    | exact BlockFacts06.block0105
    | exact BlockFacts06.block0106
    | exact BlockFacts06.block0107
    | exact BlockFacts06.block0108
    | exact BlockFacts06.block0109
    | exact BlockFacts06.block0110
    | exact BlockFacts06.block0111

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[96+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts06.block0096
    | exact FlowFacts06.block0097
    | exact FlowFacts06.block0098
    | exact FlowFacts06.block0099
    | exact FlowFacts06.block0100
    | exact FlowFacts06.block0101
    | exact FlowFacts06.block0102
    | exact FlowFacts06.block0103
    | exact FlowFacts06.block0104
    | exact FlowFacts06.block0105
    | exact FlowFacts06.block0106
    | exact FlowFacts06.block0107
    | exact FlowFacts06.block0108
    | exact FlowFacts06.block0109
    | exact FlowFacts06.block0110
    | exact FlowFacts06.block0111

end SClean.CertificateChecks06
