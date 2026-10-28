import SClean.BlockFacts34
import SClean.FlowFacts34
import SClean.BlockCount

namespace SClean.CertificateChecks34
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[544+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts34.block0544
    | exact BlockFacts34.block0545
    | exact BlockFacts34.block0546
    | exact BlockFacts34.block0547
    | exact BlockFacts34.block0548
    | exact BlockFacts34.block0549
    | exact BlockFacts34.block0550
    | exact BlockFacts34.block0551
    | exact BlockFacts34.block0552
    | exact BlockFacts34.block0553
    | exact BlockFacts34.block0554
    | exact BlockFacts34.block0555
    | exact BlockFacts34.block0556
    | exact BlockFacts34.block0557
    | exact BlockFacts34.block0558
    | exact BlockFacts34.block0559

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[544+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts34.block0544
    | exact FlowFacts34.block0545
    | exact FlowFacts34.block0546
    | exact FlowFacts34.block0547
    | exact FlowFacts34.block0548
    | exact FlowFacts34.block0549
    | exact FlowFacts34.block0550
    | exact FlowFacts34.block0551
    | exact FlowFacts34.block0552
    | exact FlowFacts34.block0553
    | exact FlowFacts34.block0554
    | exact FlowFacts34.block0555
    | exact FlowFacts34.block0556
    | exact FlowFacts34.block0557
    | exact FlowFacts34.block0558
    | exact FlowFacts34.block0559

end SClean.CertificateChecks34
