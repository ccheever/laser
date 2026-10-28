import SClean.BlockFacts09
import SClean.FlowFacts09
import SClean.BlockCount

namespace SClean.CertificateChecks09
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[144+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts09.block0144
    | exact BlockFacts09.block0145
    | exact BlockFacts09.block0146
    | exact BlockFacts09.block0147
    | exact BlockFacts09.block0148
    | exact BlockFacts09.block0149
    | exact BlockFacts09.block0150
    | exact BlockFacts09.block0151
    | exact BlockFacts09.block0152
    | exact BlockFacts09.block0153
    | exact BlockFacts09.block0154
    | exact BlockFacts09.block0155
    | exact BlockFacts09.block0156
    | exact BlockFacts09.block0157
    | exact BlockFacts09.block0158
    | exact BlockFacts09.block0159

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[144+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts09.block0144
    | exact FlowFacts09.block0145
    | exact FlowFacts09.block0146
    | exact FlowFacts09.block0147
    | exact FlowFacts09.block0148
    | exact FlowFacts09.block0149
    | exact FlowFacts09.block0150
    | exact FlowFacts09.block0151
    | exact FlowFacts09.block0152
    | exact FlowFacts09.block0153
    | exact FlowFacts09.block0154
    | exact FlowFacts09.block0155
    | exact FlowFacts09.block0156
    | exact FlowFacts09.block0157
    | exact FlowFacts09.block0158
    | exact FlowFacts09.block0159

end SClean.CertificateChecks09
