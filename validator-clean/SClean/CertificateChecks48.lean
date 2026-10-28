import SClean.BlockFacts48
import SClean.FlowFacts48
import SClean.BlockCount

namespace SClean.CertificateChecks48
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[768+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts48.block0768
    | exact BlockFacts48.block0769
    | exact BlockFacts48.block0770
    | exact BlockFacts48.block0771
    | exact BlockFacts48.block0772
    | exact BlockFacts48.block0773
    | exact BlockFacts48.block0774
    | exact BlockFacts48.block0775
    | exact BlockFacts48.block0776
    | exact BlockFacts48.block0777
    | exact BlockFacts48.block0778
    | exact BlockFacts48.block0779
    | exact BlockFacts48.block0780
    | exact BlockFacts48.block0781
    | exact BlockFacts48.block0782
    | exact BlockFacts48.block0783

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[768+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts48.block0768
    | exact FlowFacts48.block0769
    | exact FlowFacts48.block0770
    | exact FlowFacts48.block0771
    | exact FlowFacts48.block0772
    | exact FlowFacts48.block0773
    | exact FlowFacts48.block0774
    | exact FlowFacts48.block0775
    | exact FlowFacts48.block0776
    | exact FlowFacts48.block0777
    | exact FlowFacts48.block0778
    | exact FlowFacts48.block0779
    | exact FlowFacts48.block0780
    | exact FlowFacts48.block0781
    | exact FlowFacts48.block0782
    | exact FlowFacts48.block0783

end SClean.CertificateChecks48
