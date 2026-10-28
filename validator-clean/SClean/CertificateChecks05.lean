import SClean.BlockFacts05
import SClean.FlowFacts05
import SClean.BlockCount

namespace SClean.CertificateChecks05
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[80+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts05.block0080
    | exact BlockFacts05.block0081
    | exact BlockFacts05.block0082
    | exact BlockFacts05.block0083
    | exact BlockFacts05.block0084
    | exact BlockFacts05.block0085
    | exact BlockFacts05.block0086
    | exact BlockFacts05.block0087
    | exact BlockFacts05.block0088
    | exact BlockFacts05.block0089
    | exact BlockFacts05.block0090
    | exact BlockFacts05.block0091
    | exact BlockFacts05.block0092
    | exact BlockFacts05.block0093
    | exact BlockFacts05.block0094
    | exact BlockFacts05.block0095

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[80+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts05.block0080
    | exact FlowFacts05.block0081
    | exact FlowFacts05.block0082
    | exact FlowFacts05.block0083
    | exact FlowFacts05.block0084
    | exact FlowFacts05.block0085
    | exact FlowFacts05.block0086
    | exact FlowFacts05.block0087
    | exact FlowFacts05.block0088
    | exact FlowFacts05.block0089
    | exact FlowFacts05.block0090
    | exact FlowFacts05.block0091
    | exact FlowFacts05.block0092
    | exact FlowFacts05.block0093
    | exact FlowFacts05.block0094
    | exact FlowFacts05.block0095

end SClean.CertificateChecks05
