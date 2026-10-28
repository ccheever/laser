import SClean.BlockFacts01
import SClean.FlowFacts01
import SClean.BlockCount

namespace SClean.CertificateChecks01
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[16+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts01.block0016
    | exact BlockFacts01.block0017
    | exact BlockFacts01.block0018
    | exact BlockFacts01.block0019
    | exact BlockFacts01.block0020
    | exact BlockFacts01.block0021
    | exact BlockFacts01.block0022
    | exact BlockFacts01.block0023
    | exact BlockFacts01.block0024
    | exact BlockFacts01.block0025
    | exact BlockFacts01.block0026
    | exact BlockFacts01.block0027
    | exact BlockFacts01.block0028
    | exact BlockFacts01.block0029
    | exact BlockFacts01.block0030
    | exact BlockFacts01.block0031

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[16+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts01.block0016
    | exact FlowFacts01.block0017
    | exact FlowFacts01.block0018
    | exact FlowFacts01.block0019
    | exact FlowFacts01.block0020
    | exact FlowFacts01.block0021
    | exact FlowFacts01.block0022
    | exact FlowFacts01.block0023
    | exact FlowFacts01.block0024
    | exact FlowFacts01.block0025
    | exact FlowFacts01.block0026
    | exact FlowFacts01.block0027
    | exact FlowFacts01.block0028
    | exact FlowFacts01.block0029
    | exact FlowFacts01.block0030
    | exact FlowFacts01.block0031

end SClean.CertificateChecks01
