import SClean.BlockFacts04
import SClean.FlowFacts04
import SClean.BlockCount

namespace SClean.CertificateChecks04
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[64+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts04.block0064
    | exact BlockFacts04.block0065
    | exact BlockFacts04.block0066
    | exact BlockFacts04.block0067
    | exact BlockFacts04.block0068
    | exact BlockFacts04.block0069
    | exact BlockFacts04.block0070
    | exact BlockFacts04.block0071
    | exact BlockFacts04.block0072
    | exact BlockFacts04.block0073
    | exact BlockFacts04.block0074
    | exact BlockFacts04.block0075
    | exact BlockFacts04.block0076
    | exact BlockFacts04.block0077
    | exact BlockFacts04.block0078
    | exact BlockFacts04.block0079

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[64+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts04.block0064
    | exact FlowFacts04.block0065
    | exact FlowFacts04.block0066
    | exact FlowFacts04.block0067
    | exact FlowFacts04.block0068
    | exact FlowFacts04.block0069
    | exact FlowFacts04.block0070
    | exact FlowFacts04.block0071
    | exact FlowFacts04.block0072
    | exact FlowFacts04.block0073
    | exact FlowFacts04.block0074
    | exact FlowFacts04.block0075
    | exact FlowFacts04.block0076
    | exact FlowFacts04.block0077
    | exact FlowFacts04.block0078
    | exact FlowFacts04.block0079

end SClean.CertificateChecks04
