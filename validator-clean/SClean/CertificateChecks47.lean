import SClean.BlockFacts47
import SClean.FlowFacts47
import SClean.BlockCount

namespace SClean.CertificateChecks47
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[752+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts47.block0752
    | exact BlockFacts47.block0753
    | exact BlockFacts47.block0754
    | exact BlockFacts47.block0755
    | exact BlockFacts47.block0756
    | exact BlockFacts47.block0757
    | exact BlockFacts47.block0758
    | exact BlockFacts47.block0759
    | exact BlockFacts47.block0760
    | exact BlockFacts47.block0761
    | exact BlockFacts47.block0762
    | exact BlockFacts47.block0763
    | exact BlockFacts47.block0764
    | exact BlockFacts47.block0765
    | exact BlockFacts47.block0766
    | exact BlockFacts47.block0767

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[752+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts47.block0752
    | exact FlowFacts47.block0753
    | exact FlowFacts47.block0754
    | exact FlowFacts47.block0755
    | exact FlowFacts47.block0756
    | exact FlowFacts47.block0757
    | exact FlowFacts47.block0758
    | exact FlowFacts47.block0759
    | exact FlowFacts47.block0760
    | exact FlowFacts47.block0761
    | exact FlowFacts47.block0762
    | exact FlowFacts47.block0763
    | exact FlowFacts47.block0764
    | exact FlowFacts47.block0765
    | exact FlowFacts47.block0766
    | exact FlowFacts47.block0767

end SClean.CertificateChecks47
