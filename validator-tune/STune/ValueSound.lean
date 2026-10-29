import STune.ValueChecks

/-! [inferred] All 964 block shapes, local symbolic recipes and predecessor
Boolean obligations are concrete kernel facts. Calls remain named summary
cuts; memory-load names need a proved machine interpretation in the rows.
-- @ref LLP 0002.003#34-producers — no diagnostic evaluation is used as a theorem.
-/
namespace STune.ValueSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal

theorem block_count : proposal.blocks.size = 964 := by decide +kernel

theorem checked (index : Nat) (bound : index < 964) :
    Checker.block index = true ∧ Symbolic.check (proposal.blocks[index]?.getD default) = true := by
  have chunkBound : index/16 < 61 := by omega
  have all := Array.all_eq_true.mp ValueChecks.chunks (index/16) (by simpa using chunkBound)
  rw [Array.getElem_range] at all
  have offsetBound : index%16 < min 16 (964-16*(index/16)) := by omega
  have found := Array.all_eq_true.mp all (index%16) (by simpa using offsetBound)
  rw [Array.getElem_range] at found
  have restore : 16*(index/16)+index%16 = index := by omega
  simp only [restore,Bool.and_eq_true] at found
  exact found

#print axioms checked
end STune.ValueSound
