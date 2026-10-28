import SClean.BlockFacts11
import SClean.FlowFacts11
import SClean.BlockCount

namespace SClean.CertificateChecks11
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[176+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts11.block0176
    | exact BlockFacts11.block0177
    | exact BlockFacts11.block0178
    | exact BlockFacts11.block0179
    | exact BlockFacts11.block0180
    | exact BlockFacts11.block0181
    | exact BlockFacts11.block0182
    | exact BlockFacts11.block0183
    | exact BlockFacts11.block0184
    | exact BlockFacts11.block0185
    | exact BlockFacts11.block0186
    | exact BlockFacts11.block0187
    | exact BlockFacts11.block0188
    | exact BlockFacts11.block0189
    | exact BlockFacts11.block0190
    | exact BlockFacts11.block0191

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[176+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts11.block0176
    | exact FlowFacts11.block0177
    | exact FlowFacts11.block0178
    | exact FlowFacts11.block0179
    | exact FlowFacts11.block0180
    | exact FlowFacts11.block0181
    | exact FlowFacts11.block0182
    | exact FlowFacts11.block0183
    | exact FlowFacts11.block0184
    | exact FlowFacts11.block0185
    | exact FlowFacts11.block0186
    | exact FlowFacts11.block0187
    | exact FlowFacts11.block0188
    | exact FlowFacts11.block0189
    | exact FlowFacts11.block0190
    | exact FlowFacts11.block0191

end SClean.CertificateChecks11
