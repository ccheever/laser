import SClean.BlockFacts54
import SClean.FlowFacts54
import SClean.BlockCount

namespace SClean.CertificateChecks54
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[864+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts54.block0864
    | exact BlockFacts54.block0865
    | exact BlockFacts54.block0866
    | exact BlockFacts54.block0867
    | exact BlockFacts54.block0868
    | exact BlockFacts54.block0869
    | exact BlockFacts54.block0870
    | exact BlockFacts54.block0871
    | exact BlockFacts54.block0872
    | exact BlockFacts54.block0873
    | exact BlockFacts54.block0874
    | exact BlockFacts54.block0875
    | exact BlockFacts54.block0876
    | exact BlockFacts54.block0877
    | exact BlockFacts54.block0878
    | exact BlockFacts54.block0879

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[864+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts54.block0864
    | exact FlowFacts54.block0865
    | exact FlowFacts54.block0866
    | exact FlowFacts54.block0867
    | exact FlowFacts54.block0868
    | exact FlowFacts54.block0869
    | exact FlowFacts54.block0870
    | exact FlowFacts54.block0871
    | exact FlowFacts54.block0872
    | exact FlowFacts54.block0873
    | exact FlowFacts54.block0874
    | exact FlowFacts54.block0875
    | exact FlowFacts54.block0876
    | exact FlowFacts54.block0877
    | exact FlowFacts54.block0878
    | exact FlowFacts54.block0879

end SClean.CertificateChecks54
