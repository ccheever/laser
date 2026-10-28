import SClean.BlockFacts43
import SClean.FlowFacts43
import SClean.BlockCount

namespace SClean.CertificateChecks43
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[688+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts43.block0688
    | exact BlockFacts43.block0689
    | exact BlockFacts43.block0690
    | exact BlockFacts43.block0691
    | exact BlockFacts43.block0692
    | exact BlockFacts43.block0693
    | exact BlockFacts43.block0694
    | exact BlockFacts43.block0695
    | exact BlockFacts43.block0696
    | exact BlockFacts43.block0697
    | exact BlockFacts43.block0698
    | exact BlockFacts43.block0699
    | exact BlockFacts43.block0700
    | exact BlockFacts43.block0701
    | exact BlockFacts43.block0702
    | exact BlockFacts43.block0703

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[688+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts43.block0688
    | exact FlowFacts43.block0689
    | exact FlowFacts43.block0690
    | exact FlowFacts43.block0691
    | exact FlowFacts43.block0692
    | exact FlowFacts43.block0693
    | exact FlowFacts43.block0694
    | exact FlowFacts43.block0695
    | exact FlowFacts43.block0696
    | exact FlowFacts43.block0697
    | exact FlowFacts43.block0698
    | exact FlowFacts43.block0699
    | exact FlowFacts43.block0700
    | exact FlowFacts43.block0701
    | exact FlowFacts43.block0702
    | exact FlowFacts43.block0703

end SClean.CertificateChecks43
