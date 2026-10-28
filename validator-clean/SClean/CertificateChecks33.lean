import SClean.BlockFacts33
import SClean.FlowFacts33
import SClean.BlockCount

namespace SClean.CertificateChecks33
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[528+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts33.block0528
    | exact BlockFacts33.block0529
    | exact BlockFacts33.block0530
    | exact BlockFacts33.block0531
    | exact BlockFacts33.block0532
    | exact BlockFacts33.block0533
    | exact BlockFacts33.block0534
    | exact BlockFacts33.block0535
    | exact BlockFacts33.block0536
    | exact BlockFacts33.block0537
    | exact BlockFacts33.block0538
    | exact BlockFacts33.block0539
    | exact BlockFacts33.block0540
    | exact BlockFacts33.block0541
    | exact BlockFacts33.block0542
    | exact BlockFacts33.block0543

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[528+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts33.block0528
    | exact FlowFacts33.block0529
    | exact FlowFacts33.block0530
    | exact FlowFacts33.block0531
    | exact FlowFacts33.block0532
    | exact FlowFacts33.block0533
    | exact FlowFacts33.block0534
    | exact FlowFacts33.block0535
    | exact FlowFacts33.block0536
    | exact FlowFacts33.block0537
    | exact FlowFacts33.block0538
    | exact FlowFacts33.block0539
    | exact FlowFacts33.block0540
    | exact FlowFacts33.block0541
    | exact FlowFacts33.block0542
    | exact FlowFacts33.block0543

end SClean.CertificateChecks33
