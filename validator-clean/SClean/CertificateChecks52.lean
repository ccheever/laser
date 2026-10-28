import SClean.BlockFacts52
import SClean.FlowFacts52
import SClean.BlockCount

namespace SClean.CertificateChecks52
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[832+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts52.block0832
    | exact BlockFacts52.block0833
    | exact BlockFacts52.block0834
    | exact BlockFacts52.block0835
    | exact BlockFacts52.block0836
    | exact BlockFacts52.block0837
    | exact BlockFacts52.block0838
    | exact BlockFacts52.block0839
    | exact BlockFacts52.block0840
    | exact BlockFacts52.block0841
    | exact BlockFacts52.block0842
    | exact BlockFacts52.block0843
    | exact BlockFacts52.block0844
    | exact BlockFacts52.block0845
    | exact BlockFacts52.block0846
    | exact BlockFacts52.block0847

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[832+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts52.block0832
    | exact FlowFacts52.block0833
    | exact FlowFacts52.block0834
    | exact FlowFacts52.block0835
    | exact FlowFacts52.block0836
    | exact FlowFacts52.block0837
    | exact FlowFacts52.block0838
    | exact FlowFacts52.block0839
    | exact FlowFacts52.block0840
    | exact FlowFacts52.block0841
    | exact FlowFacts52.block0842
    | exact FlowFacts52.block0843
    | exact FlowFacts52.block0844
    | exact FlowFacts52.block0845
    | exact FlowFacts52.block0846
    | exact FlowFacts52.block0847

end SClean.CertificateChecks52
