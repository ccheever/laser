import SClean.BlockFacts53
import SClean.FlowFacts53
import SClean.BlockCount

namespace SClean.CertificateChecks53
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[848+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts53.block0848
    | exact BlockFacts53.block0849
    | exact BlockFacts53.block0850
    | exact BlockFacts53.block0851
    | exact BlockFacts53.block0852
    | exact BlockFacts53.block0853
    | exact BlockFacts53.block0854
    | exact BlockFacts53.block0855
    | exact BlockFacts53.block0856
    | exact BlockFacts53.block0857
    | exact BlockFacts53.block0858
    | exact BlockFacts53.block0859
    | exact BlockFacts53.block0860
    | exact BlockFacts53.block0861
    | exact BlockFacts53.block0862
    | exact BlockFacts53.block0863

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[848+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts53.block0848
    | exact FlowFacts53.block0849
    | exact FlowFacts53.block0850
    | exact FlowFacts53.block0851
    | exact FlowFacts53.block0852
    | exact FlowFacts53.block0853
    | exact FlowFacts53.block0854
    | exact FlowFacts53.block0855
    | exact FlowFacts53.block0856
    | exact FlowFacts53.block0857
    | exact FlowFacts53.block0858
    | exact FlowFacts53.block0859
    | exact FlowFacts53.block0860
    | exact FlowFacts53.block0861
    | exact FlowFacts53.block0862
    | exact FlowFacts53.block0863

end SClean.CertificateChecks53
