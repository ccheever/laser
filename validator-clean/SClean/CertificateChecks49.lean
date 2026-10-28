import SClean.BlockFacts49
import SClean.FlowFacts49
import SClean.BlockCount

namespace SClean.CertificateChecks49
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[784+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts49.block0784
    | exact BlockFacts49.block0785
    | exact BlockFacts49.block0786
    | exact BlockFacts49.block0787
    | exact BlockFacts49.block0788
    | exact BlockFacts49.block0789
    | exact BlockFacts49.block0790
    | exact BlockFacts49.block0791
    | exact BlockFacts49.block0792
    | exact BlockFacts49.block0793
    | exact BlockFacts49.block0794
    | exact BlockFacts49.block0795
    | exact BlockFacts49.block0796
    | exact BlockFacts49.block0797
    | exact BlockFacts49.block0798
    | exact BlockFacts49.block0799

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[784+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts49.block0784
    | exact FlowFacts49.block0785
    | exact FlowFacts49.block0786
    | exact FlowFacts49.block0787
    | exact FlowFacts49.block0788
    | exact FlowFacts49.block0789
    | exact FlowFacts49.block0790
    | exact FlowFacts49.block0791
    | exact FlowFacts49.block0792
    | exact FlowFacts49.block0793
    | exact FlowFacts49.block0794
    | exact FlowFacts49.block0795
    | exact FlowFacts49.block0796
    | exact FlowFacts49.block0797
    | exact FlowFacts49.block0798
    | exact FlowFacts49.block0799

end SClean.CertificateChecks49
