import SClean.BlockFacts00
import SClean.FlowFacts00
import SClean.BlockCount

namespace SClean.CertificateChecks00
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[0+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts00.block0000
    | exact BlockFacts00.block0001
    | exact BlockFacts00.block0002
    | exact BlockFacts00.block0003
    | exact BlockFacts00.block0004
    | exact BlockFacts00.block0005
    | exact BlockFacts00.block0006
    | exact BlockFacts00.block0007
    | exact BlockFacts00.block0008
    | exact BlockFacts00.block0009
    | exact BlockFacts00.block0010
    | exact BlockFacts00.block0011
    | exact BlockFacts00.block0012
    | exact BlockFacts00.block0013
    | exact BlockFacts00.block0014
    | exact BlockFacts00.block0015

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[0+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts00.block0000
    | exact FlowFacts00.block0001
    | exact FlowFacts00.block0002
    | exact FlowFacts00.block0003
    | exact FlowFacts00.block0004
    | exact FlowFacts00.block0005
    | exact FlowFacts00.block0006
    | exact FlowFacts00.block0007
    | exact FlowFacts00.block0008
    | exact FlowFacts00.block0009
    | exact FlowFacts00.block0010
    | exact FlowFacts00.block0011
    | exact FlowFacts00.block0012
    | exact FlowFacts00.block0013
    | exact FlowFacts00.block0014
    | exact FlowFacts00.block0015

end SClean.CertificateChecks00
