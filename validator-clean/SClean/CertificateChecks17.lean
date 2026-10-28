import SClean.BlockFacts17
import SClean.FlowFacts17
import SClean.BlockCount

namespace SClean.CertificateChecks17
-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (offset : Nat) (bound : offset < 16) :
  Tables.check (BlockData.blocks[272+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact BlockFacts17.block0272
    | exact BlockFacts17.block0273
    | exact BlockFacts17.block0274
    | exact BlockFacts17.block0275
    | exact BlockFacts17.block0276
    | exact BlockFacts17.block0277
    | exact BlockFacts17.block0278
    | exact BlockFacts17.block0279
    | exact BlockFacts17.block0280
    | exact BlockFacts17.block0281
    | exact BlockFacts17.block0282
    | exact BlockFacts17.block0283
    | exact BlockFacts17.block0284
    | exact BlockFacts17.block0285
    | exact BlockFacts17.block0286
    | exact BlockFacts17.block0287

theorem flow (offset : Nat) (bound : offset < 16) :
  Flow.check (BlockData.blocks[272+offset]'(by rw [BlockCount.count]; omega)) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact FlowFacts17.block0272
    | exact FlowFacts17.block0273
    | exact FlowFacts17.block0274
    | exact FlowFacts17.block0275
    | exact FlowFacts17.block0276
    | exact FlowFacts17.block0277
    | exact FlowFacts17.block0278
    | exact FlowFacts17.block0279
    | exact FlowFacts17.block0280
    | exact FlowFacts17.block0281
    | exact FlowFacts17.block0282
    | exact FlowFacts17.block0283
    | exact FlowFacts17.block0284
    | exact FlowFacts17.block0285
    | exact FlowFacts17.block0286
    | exact FlowFacts17.block0287

end SClean.CertificateChecks17
