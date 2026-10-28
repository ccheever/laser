import SClean.BlockFacts37
import SClean.FlowFacts37
import SClean.BlockCount

namespace SClean.CertificateChecks37
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[592+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts37.block0592
    | exact BlockFacts37.block0593
    | exact BlockFacts37.block0594
    | exact BlockFacts37.block0595
    | exact BlockFacts37.block0596
    | exact BlockFacts37.block0597
    | exact BlockFacts37.block0598
    | exact BlockFacts37.block0599
    | exact BlockFacts37.block0600
    | exact BlockFacts37.block0601
    | exact BlockFacts37.block0602
    | exact BlockFacts37.block0603
    | exact BlockFacts37.block0604
    | exact BlockFacts37.block0605
    | exact BlockFacts37.block0606
    | exact BlockFacts37.block0607

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[592+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts37.block0592
    | exact FlowFacts37.block0593
    | exact FlowFacts37.block0594
    | exact FlowFacts37.block0595
    | exact FlowFacts37.block0596
    | exact FlowFacts37.block0597
    | exact FlowFacts37.block0598
    | exact FlowFacts37.block0599
    | exact FlowFacts37.block0600
    | exact FlowFacts37.block0601
    | exact FlowFacts37.block0602
    | exact FlowFacts37.block0603
    | exact FlowFacts37.block0604
    | exact FlowFacts37.block0605
    | exact FlowFacts37.block0606
    | exact FlowFacts37.block0607

end SClean.CertificateChecks37
