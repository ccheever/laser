import SClean.BlockFacts42
import SClean.FlowFacts42
import SClean.BlockCount

namespace SClean.CertificateChecks42
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[672+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts42.block0672
    | exact BlockFacts42.block0673
    | exact BlockFacts42.block0674
    | exact BlockFacts42.block0675
    | exact BlockFacts42.block0676
    | exact BlockFacts42.block0677
    | exact BlockFacts42.block0678
    | exact BlockFacts42.block0679
    | exact BlockFacts42.block0680
    | exact BlockFacts42.block0681
    | exact BlockFacts42.block0682
    | exact BlockFacts42.block0683
    | exact BlockFacts42.block0684
    | exact BlockFacts42.block0685
    | exact BlockFacts42.block0686
    | exact BlockFacts42.block0687

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[672+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts42.block0672
    | exact FlowFacts42.block0673
    | exact FlowFacts42.block0674
    | exact FlowFacts42.block0675
    | exact FlowFacts42.block0676
    | exact FlowFacts42.block0677
    | exact FlowFacts42.block0678
    | exact FlowFacts42.block0679
    | exact FlowFacts42.block0680
    | exact FlowFacts42.block0681
    | exact FlowFacts42.block0682
    | exact FlowFacts42.block0683
    | exact FlowFacts42.block0684
    | exact FlowFacts42.block0685
    | exact FlowFacts42.block0686
    | exact FlowFacts42.block0687

end SClean.CertificateChecks42
