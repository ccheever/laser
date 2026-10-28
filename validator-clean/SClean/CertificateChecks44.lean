import SClean.BlockFacts44
import SClean.FlowFacts44
import SClean.BlockCount

namespace SClean.CertificateChecks44
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[704+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts44.block0704
    | exact BlockFacts44.block0705
    | exact BlockFacts44.block0706
    | exact BlockFacts44.block0707
    | exact BlockFacts44.block0708
    | exact BlockFacts44.block0709
    | exact BlockFacts44.block0710
    | exact BlockFacts44.block0711
    | exact BlockFacts44.block0712
    | exact BlockFacts44.block0713
    | exact BlockFacts44.block0714
    | exact BlockFacts44.block0715
    | exact BlockFacts44.block0716
    | exact BlockFacts44.block0717
    | exact BlockFacts44.block0718
    | exact BlockFacts44.block0719

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[704+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts44.block0704
    | exact FlowFacts44.block0705
    | exact FlowFacts44.block0706
    | exact FlowFacts44.block0707
    | exact FlowFacts44.block0708
    | exact FlowFacts44.block0709
    | exact FlowFacts44.block0710
    | exact FlowFacts44.block0711
    | exact FlowFacts44.block0712
    | exact FlowFacts44.block0713
    | exact FlowFacts44.block0714
    | exact FlowFacts44.block0715
    | exact FlowFacts44.block0716
    | exact FlowFacts44.block0717
    | exact FlowFacts44.block0718
    | exact FlowFacts44.block0719

end SClean.CertificateChecks44
