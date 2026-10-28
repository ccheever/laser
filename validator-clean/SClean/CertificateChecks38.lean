import SClean.BlockFacts38
import SClean.FlowFacts38
import SClean.BlockCount

namespace SClean.CertificateChecks38
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[608+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts38.block0608
    | exact BlockFacts38.block0609
    | exact BlockFacts38.block0610
    | exact BlockFacts38.block0611
    | exact BlockFacts38.block0612
    | exact BlockFacts38.block0613
    | exact BlockFacts38.block0614
    | exact BlockFacts38.block0615
    | exact BlockFacts38.block0616
    | exact BlockFacts38.block0617
    | exact BlockFacts38.block0618
    | exact BlockFacts38.block0619
    | exact BlockFacts38.block0620
    | exact BlockFacts38.block0621
    | exact BlockFacts38.block0622
    | exact BlockFacts38.block0623

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[608+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts38.block0608
    | exact FlowFacts38.block0609
    | exact FlowFacts38.block0610
    | exact FlowFacts38.block0611
    | exact FlowFacts38.block0612
    | exact FlowFacts38.block0613
    | exact FlowFacts38.block0614
    | exact FlowFacts38.block0615
    | exact FlowFacts38.block0616
    | exact FlowFacts38.block0617
    | exact FlowFacts38.block0618
    | exact FlowFacts38.block0619
    | exact FlowFacts38.block0620
    | exact FlowFacts38.block0621
    | exact FlowFacts38.block0622
    | exact FlowFacts38.block0623

end SClean.CertificateChecks38
