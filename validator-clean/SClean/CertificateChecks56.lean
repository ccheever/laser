import SClean.BlockFacts56
import SClean.FlowFacts56
import SClean.BlockCount

namespace SClean.CertificateChecks56
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 5) :
  Tables.check (BlockData.blocks[896+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts56.block0896
    | exact BlockFacts56.block0897
    | exact BlockFacts56.block0898
    | exact BlockFacts56.block0899
    | exact BlockFacts56.block0900

theorem flow (offset : Nat) (bound : offset < 5) :
  Flow.check (BlockData.blocks[896+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts56.block0896
    | exact FlowFacts56.block0897
    | exact FlowFacts56.block0898
    | exact FlowFacts56.block0899
    | exact FlowFacts56.block0900

end SClean.CertificateChecks56
