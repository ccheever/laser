import SClean.BlockFacts02
import SClean.FlowFacts02
import SClean.BlockCount

namespace SClean.CertificateChecks02
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[32+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts02.block0032
    | exact BlockFacts02.block0033
    | exact BlockFacts02.block0034
    | exact BlockFacts02.block0035
    | exact BlockFacts02.block0036
    | exact BlockFacts02.block0037
    | exact BlockFacts02.block0038
    | exact BlockFacts02.block0039
    | exact BlockFacts02.block0040
    | exact BlockFacts02.block0041
    | exact BlockFacts02.block0042
    | exact BlockFacts02.block0043
    | exact BlockFacts02.block0044
    | exact BlockFacts02.block0045
    | exact BlockFacts02.block0046
    | exact BlockFacts02.block0047

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[32+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts02.block0032
    | exact FlowFacts02.block0033
    | exact FlowFacts02.block0034
    | exact FlowFacts02.block0035
    | exact FlowFacts02.block0036
    | exact FlowFacts02.block0037
    | exact FlowFacts02.block0038
    | exact FlowFacts02.block0039
    | exact FlowFacts02.block0040
    | exact FlowFacts02.block0041
    | exact FlowFacts02.block0042
    | exact FlowFacts02.block0043
    | exact FlowFacts02.block0044
    | exact FlowFacts02.block0045
    | exact FlowFacts02.block0046
    | exact FlowFacts02.block0047

end SClean.CertificateChecks02
