import SClean.BlockFacts07
import SClean.FlowFacts07
import SClean.BlockCount

namespace SClean.CertificateChecks07
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[112+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts07.block0112
    | exact BlockFacts07.block0113
    | exact BlockFacts07.block0114
    | exact BlockFacts07.block0115
    | exact BlockFacts07.block0116
    | exact BlockFacts07.block0117
    | exact BlockFacts07.block0118
    | exact BlockFacts07.block0119
    | exact BlockFacts07.block0120
    | exact BlockFacts07.block0121
    | exact BlockFacts07.block0122
    | exact BlockFacts07.block0123
    | exact BlockFacts07.block0124
    | exact BlockFacts07.block0125
    | exact BlockFacts07.block0126
    | exact BlockFacts07.block0127

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[112+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts07.block0112
    | exact FlowFacts07.block0113
    | exact FlowFacts07.block0114
    | exact FlowFacts07.block0115
    | exact FlowFacts07.block0116
    | exact FlowFacts07.block0117
    | exact FlowFacts07.block0118
    | exact FlowFacts07.block0119
    | exact FlowFacts07.block0120
    | exact FlowFacts07.block0121
    | exact FlowFacts07.block0122
    | exact FlowFacts07.block0123
    | exact FlowFacts07.block0124
    | exact FlowFacts07.block0125
    | exact FlowFacts07.block0126
    | exact FlowFacts07.block0127

end SClean.CertificateChecks07
