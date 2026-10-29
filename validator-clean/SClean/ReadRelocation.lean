import SClean.RegionMemory

/-! [inferred] Corresponding bytes give equal words at distinct addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use byte correspondence for relocated lane reads.
-/
namespace SClean.ReadRelocation
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxHeartbeats 1000000

theorem read (source target : Mem) (left right : Addr) (bytes : Nat)
    (equal : ∀ i, i < bytes → source (left+BitVec.ofNat 64 i) = target (right+BitVec.ofNat 64 i)) :
    source.readLE left bytes = target.readLE right bytes := by
  induction bytes generalizing left right with
  | zero => rfl
  | succ bytes ih =>
    simp only [Mem.readLE]
    congr 2
    · apply ih
      intro i bound
      have advance (address : Addr) : (address+1)+BitVec.ofNat 64 i = address+BitVec.ofNat 64 (i+1) := by
        rw [BitVec.ofNat_add,BitVec.add_assoc,BitVec.add_comm 1]
        rfl
      rw [advance left,advance right]
      exact equal (i+1) (by omega)
    · simpa using equal 0 (by omega)

#print axioms read
end SClean.ReadRelocation
