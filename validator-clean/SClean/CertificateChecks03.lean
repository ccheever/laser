import SClean.BlockFacts03
import SClean.FlowFacts03
import SClean.BlockCount

namespace SClean.CertificateChecks03
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[48+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts03.block0048
    | exact BlockFacts03.block0049
    | exact BlockFacts03.block0050
    | exact BlockFacts03.block0051
    | exact BlockFacts03.block0052
    | exact BlockFacts03.block0053
    | exact BlockFacts03.block0054
    | exact BlockFacts03.block0055
    | exact BlockFacts03.block0056
    | exact BlockFacts03.block0057
    | exact BlockFacts03.block0058
    | exact BlockFacts03.block0059
    | exact BlockFacts03.block0060
    | exact BlockFacts03.block0061
    | exact BlockFacts03.block0062
    | exact BlockFacts03.block0063

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[48+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts03.block0048
    | exact FlowFacts03.block0049
    | exact FlowFacts03.block0050
    | exact FlowFacts03.block0051
    | exact FlowFacts03.block0052
    | exact FlowFacts03.block0053
    | exact FlowFacts03.block0054
    | exact FlowFacts03.block0055
    | exact FlowFacts03.block0056
    | exact FlowFacts03.block0057
    | exact FlowFacts03.block0058
    | exact FlowFacts03.block0059
    | exact FlowFacts03.block0060
    | exact FlowFacts03.block0061
    | exact FlowFacts03.block0062
    | exact FlowFacts03.block0063

end SClean.CertificateChecks03
