import SClean.BlockFacts32
import SClean.FlowFacts32
import SClean.BlockCount

namespace SClean.CertificateChecks32
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[512+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts32.block0512
    | exact BlockFacts32.block0513
    | exact BlockFacts32.block0514
    | exact BlockFacts32.block0515
    | exact BlockFacts32.block0516
    | exact BlockFacts32.block0517
    | exact BlockFacts32.block0518
    | exact BlockFacts32.block0519
    | exact BlockFacts32.block0520
    | exact BlockFacts32.block0521
    | exact BlockFacts32.block0522
    | exact BlockFacts32.block0523
    | exact BlockFacts32.block0524
    | exact BlockFacts32.block0525
    | exact BlockFacts32.block0526
    | exact BlockFacts32.block0527

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[512+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts32.block0512
    | exact FlowFacts32.block0513
    | exact FlowFacts32.block0514
    | exact FlowFacts32.block0515
    | exact FlowFacts32.block0516
    | exact FlowFacts32.block0517
    | exact FlowFacts32.block0518
    | exact FlowFacts32.block0519
    | exact FlowFacts32.block0520
    | exact FlowFacts32.block0521
    | exact FlowFacts32.block0522
    | exact FlowFacts32.block0523
    | exact FlowFacts32.block0524
    | exact FlowFacts32.block0525
    | exact FlowFacts32.block0526
    | exact FlowFacts32.block0527

end SClean.CertificateChecks32
