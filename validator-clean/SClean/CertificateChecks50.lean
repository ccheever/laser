import SClean.BlockFacts50
import SClean.FlowFacts50
import SClean.BlockCount

namespace SClean.CertificateChecks50
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[800+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts50.block0800
    | exact BlockFacts50.block0801
    | exact BlockFacts50.block0802
    | exact BlockFacts50.block0803
    | exact BlockFacts50.block0804
    | exact BlockFacts50.block0805
    | exact BlockFacts50.block0806
    | exact BlockFacts50.block0807
    | exact BlockFacts50.block0808
    | exact BlockFacts50.block0809
    | exact BlockFacts50.block0810
    | exact BlockFacts50.block0811
    | exact BlockFacts50.block0812
    | exact BlockFacts50.block0813
    | exact BlockFacts50.block0814
    | exact BlockFacts50.block0815

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[800+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts50.block0800
    | exact FlowFacts50.block0801
    | exact FlowFacts50.block0802
    | exact FlowFacts50.block0803
    | exact FlowFacts50.block0804
    | exact FlowFacts50.block0805
    | exact FlowFacts50.block0806
    | exact FlowFacts50.block0807
    | exact FlowFacts50.block0808
    | exact FlowFacts50.block0809
    | exact FlowFacts50.block0810
    | exact FlowFacts50.block0811
    | exact FlowFacts50.block0812
    | exact FlowFacts50.block0813
    | exact FlowFacts50.block0814
    | exact FlowFacts50.block0815

end SClean.CertificateChecks50
