import SClean.BlockFacts10
import SClean.FlowFacts10
import SClean.BlockCount

namespace SClean.CertificateChecks10
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[160+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts10.block0160
    | exact BlockFacts10.block0161
    | exact BlockFacts10.block0162
    | exact BlockFacts10.block0163
    | exact BlockFacts10.block0164
    | exact BlockFacts10.block0165
    | exact BlockFacts10.block0166
    | exact BlockFacts10.block0167
    | exact BlockFacts10.block0168
    | exact BlockFacts10.block0169
    | exact BlockFacts10.block0170
    | exact BlockFacts10.block0171
    | exact BlockFacts10.block0172
    | exact BlockFacts10.block0173
    | exact BlockFacts10.block0174
    | exact BlockFacts10.block0175

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[160+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts10.block0160
    | exact FlowFacts10.block0161
    | exact FlowFacts10.block0162
    | exact FlowFacts10.block0163
    | exact FlowFacts10.block0164
    | exact FlowFacts10.block0165
    | exact FlowFacts10.block0166
    | exact FlowFacts10.block0167
    | exact FlowFacts10.block0168
    | exact FlowFacts10.block0169
    | exact FlowFacts10.block0170
    | exact FlowFacts10.block0171
    | exact FlowFacts10.block0172
    | exact FlowFacts10.block0173
    | exact FlowFacts10.block0174
    | exact FlowFacts10.block0175

end SClean.CertificateChecks10
