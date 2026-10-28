import SClean.BlockFacts45
import SClean.FlowFacts45
import SClean.BlockCount

namespace SClean.CertificateChecks45
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[720+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts45.block0720
    | exact BlockFacts45.block0721
    | exact BlockFacts45.block0722
    | exact BlockFacts45.block0723
    | exact BlockFacts45.block0724
    | exact BlockFacts45.block0725
    | exact BlockFacts45.block0726
    | exact BlockFacts45.block0727
    | exact BlockFacts45.block0728
    | exact BlockFacts45.block0729
    | exact BlockFacts45.block0730
    | exact BlockFacts45.block0731
    | exact BlockFacts45.block0732
    | exact BlockFacts45.block0733
    | exact BlockFacts45.block0734
    | exact BlockFacts45.block0735

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[720+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts45.block0720
    | exact FlowFacts45.block0721
    | exact FlowFacts45.block0722
    | exact FlowFacts45.block0723
    | exact FlowFacts45.block0724
    | exact FlowFacts45.block0725
    | exact FlowFacts45.block0726
    | exact FlowFacts45.block0727
    | exact FlowFacts45.block0728
    | exact FlowFacts45.block0729
    | exact FlowFacts45.block0730
    | exact FlowFacts45.block0731
    | exact FlowFacts45.block0732
    | exact FlowFacts45.block0733
    | exact FlowFacts45.block0734
    | exact FlowFacts45.block0735

end SClean.CertificateChecks45
