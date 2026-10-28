import SClean.BlockFacts51
import SClean.FlowFacts51
import SClean.BlockCount

namespace SClean.CertificateChecks51
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[816+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts51.block0816
    | exact BlockFacts51.block0817
    | exact BlockFacts51.block0818
    | exact BlockFacts51.block0819
    | exact BlockFacts51.block0820
    | exact BlockFacts51.block0821
    | exact BlockFacts51.block0822
    | exact BlockFacts51.block0823
    | exact BlockFacts51.block0824
    | exact BlockFacts51.block0825
    | exact BlockFacts51.block0826
    | exact BlockFacts51.block0827
    | exact BlockFacts51.block0828
    | exact BlockFacts51.block0829
    | exact BlockFacts51.block0830
    | exact BlockFacts51.block0831

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[816+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts51.block0816
    | exact FlowFacts51.block0817
    | exact FlowFacts51.block0818
    | exact FlowFacts51.block0819
    | exact FlowFacts51.block0820
    | exact FlowFacts51.block0821
    | exact FlowFacts51.block0822
    | exact FlowFacts51.block0823
    | exact FlowFacts51.block0824
    | exact FlowFacts51.block0825
    | exact FlowFacts51.block0826
    | exact FlowFacts51.block0827
    | exact FlowFacts51.block0828
    | exact FlowFacts51.block0829
    | exact FlowFacts51.block0830
    | exact FlowFacts51.block0831

end SClean.CertificateChecks51
