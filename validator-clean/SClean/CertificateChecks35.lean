import SClean.BlockFacts35
import SClean.FlowFacts35
import SClean.BlockCount

namespace SClean.CertificateChecks35
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[560+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts35.block0560
    | exact BlockFacts35.block0561
    | exact BlockFacts35.block0562
    | exact BlockFacts35.block0563
    | exact BlockFacts35.block0564
    | exact BlockFacts35.block0565
    | exact BlockFacts35.block0566
    | exact BlockFacts35.block0567
    | exact BlockFacts35.block0568
    | exact BlockFacts35.block0569
    | exact BlockFacts35.block0570
    | exact BlockFacts35.block0571
    | exact BlockFacts35.block0572
    | exact BlockFacts35.block0573
    | exact BlockFacts35.block0574
    | exact BlockFacts35.block0575

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[560+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts35.block0560
    | exact FlowFacts35.block0561
    | exact FlowFacts35.block0562
    | exact FlowFacts35.block0563
    | exact FlowFacts35.block0564
    | exact FlowFacts35.block0565
    | exact FlowFacts35.block0566
    | exact FlowFacts35.block0567
    | exact FlowFacts35.block0568
    | exact FlowFacts35.block0569
    | exact FlowFacts35.block0570
    | exact FlowFacts35.block0571
    | exact FlowFacts35.block0572
    | exact FlowFacts35.block0573
    | exact FlowFacts35.block0574
    | exact FlowFacts35.block0575

end SClean.CertificateChecks35
