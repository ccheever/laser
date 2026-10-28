import SClean.BlockFacts39
import SClean.FlowFacts39
import SClean.BlockCount

namespace SClean.CertificateChecks39
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[624+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts39.block0624
    | exact BlockFacts39.block0625
    | exact BlockFacts39.block0626
    | exact BlockFacts39.block0627
    | exact BlockFacts39.block0628
    | exact BlockFacts39.block0629
    | exact BlockFacts39.block0630
    | exact BlockFacts39.block0631
    | exact BlockFacts39.block0632
    | exact BlockFacts39.block0633
    | exact BlockFacts39.block0634
    | exact BlockFacts39.block0635
    | exact BlockFacts39.block0636
    | exact BlockFacts39.block0637
    | exact BlockFacts39.block0638
    | exact BlockFacts39.block0639

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[624+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts39.block0624
    | exact FlowFacts39.block0625
    | exact FlowFacts39.block0626
    | exact FlowFacts39.block0627
    | exact FlowFacts39.block0628
    | exact FlowFacts39.block0629
    | exact FlowFacts39.block0630
    | exact FlowFacts39.block0631
    | exact FlowFacts39.block0632
    | exact FlowFacts39.block0633
    | exact FlowFacts39.block0634
    | exact FlowFacts39.block0635
    | exact FlowFacts39.block0636
    | exact FlowFacts39.block0637
    | exact FlowFacts39.block0638
    | exact FlowFacts39.block0639

end SClean.CertificateChecks39
