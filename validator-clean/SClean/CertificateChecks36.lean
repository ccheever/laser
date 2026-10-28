import SClean.BlockFacts36
import SClean.FlowFacts36
import SClean.BlockCount

namespace SClean.CertificateChecks36
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[576+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts36.block0576
    | exact BlockFacts36.block0577
    | exact BlockFacts36.block0578
    | exact BlockFacts36.block0579
    | exact BlockFacts36.block0580
    | exact BlockFacts36.block0581
    | exact BlockFacts36.block0582
    | exact BlockFacts36.block0583
    | exact BlockFacts36.block0584
    | exact BlockFacts36.block0585
    | exact BlockFacts36.block0586
    | exact BlockFacts36.block0587
    | exact BlockFacts36.block0588
    | exact BlockFacts36.block0589
    | exact BlockFacts36.block0590
    | exact BlockFacts36.block0591

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[576+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts36.block0576
    | exact FlowFacts36.block0577
    | exact FlowFacts36.block0578
    | exact FlowFacts36.block0579
    | exact FlowFacts36.block0580
    | exact FlowFacts36.block0581
    | exact FlowFacts36.block0582
    | exact FlowFacts36.block0583
    | exact FlowFacts36.block0584
    | exact FlowFacts36.block0585
    | exact FlowFacts36.block0586
    | exact FlowFacts36.block0587
    | exact FlowFacts36.block0588
    | exact FlowFacts36.block0589
    | exact FlowFacts36.block0590
    | exact FlowFacts36.block0591

end SClean.CertificateChecks36
