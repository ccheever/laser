import SClean.BlockFacts55
import SClean.FlowFacts55
import SClean.BlockCount

namespace SClean.CertificateChecks55
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[880+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts55.block0880
    | exact BlockFacts55.block0881
    | exact BlockFacts55.block0882
    | exact BlockFacts55.block0883
    | exact BlockFacts55.block0884
    | exact BlockFacts55.block0885
    | exact BlockFacts55.block0886
    | exact BlockFacts55.block0887
    | exact BlockFacts55.block0888
    | exact BlockFacts55.block0889
    | exact BlockFacts55.block0890
    | exact BlockFacts55.block0891
    | exact BlockFacts55.block0892
    | exact BlockFacts55.block0893
    | exact BlockFacts55.block0894
    | exact BlockFacts55.block0895

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[880+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts55.block0880
    | exact FlowFacts55.block0881
    | exact FlowFacts55.block0882
    | exact FlowFacts55.block0883
    | exact FlowFacts55.block0884
    | exact FlowFacts55.block0885
    | exact FlowFacts55.block0886
    | exact FlowFacts55.block0887
    | exact FlowFacts55.block0888
    | exact FlowFacts55.block0889
    | exact FlowFacts55.block0890
    | exact FlowFacts55.block0891
    | exact FlowFacts55.block0892
    | exact FlowFacts55.block0893
    | exact FlowFacts55.block0894
    | exact FlowFacts55.block0895

end SClean.CertificateChecks55
