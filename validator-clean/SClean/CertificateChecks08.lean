import SClean.BlockFacts08
import SClean.FlowFacts08
import SClean.BlockCount

namespace SClean.CertificateChecks08
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[128+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts08.block0128
    | exact BlockFacts08.block0129
    | exact BlockFacts08.block0130
    | exact BlockFacts08.block0131
    | exact BlockFacts08.block0132
    | exact BlockFacts08.block0133
    | exact BlockFacts08.block0134
    | exact BlockFacts08.block0135
    | exact BlockFacts08.block0136
    | exact BlockFacts08.block0137
    | exact BlockFacts08.block0138
    | exact BlockFacts08.block0139
    | exact BlockFacts08.block0140
    | exact BlockFacts08.block0141
    | exact BlockFacts08.block0142
    | exact BlockFacts08.block0143

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[128+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts08.block0128
    | exact FlowFacts08.block0129
    | exact FlowFacts08.block0130
    | exact FlowFacts08.block0131
    | exact FlowFacts08.block0132
    | exact FlowFacts08.block0133
    | exact FlowFacts08.block0134
    | exact FlowFacts08.block0135
    | exact FlowFacts08.block0136
    | exact FlowFacts08.block0137
    | exact FlowFacts08.block0138
    | exact FlowFacts08.block0139
    | exact FlowFacts08.block0140
    | exact FlowFacts08.block0141
    | exact FlowFacts08.block0142
    | exact FlowFacts08.block0143

end SClean.CertificateChecks08
