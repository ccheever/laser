import SClean.Boundary

/-!
[inferred] A proved offset bound and the concrete pool initialization invariant
make the relocated target byte access legal in its actual canonical region.
The offset bound remains a semantic premise; poolAddress acceptance alone
does not imply it. ThresholdGuard supplies the local guarded comparison.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — turn bounded canonical-pool reads into actual target access safety.
-/
namespace SClean.PoolLoadSafety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem byte (a : EntryInput) (target : FragmentV1Machine.State) (pool offset : Addr)
    (regions : target.entry.regions = entryRegions lexerS3 a)
    (pools : poolRegions lexerS3 a = [⟨"$threshold",.constant,pool,309,1,false⟩])
    (nowrap : pool.toNat+309 ≤ 2^64)
    (initialized : ∀ i, i < 309 → target.initialized (pool+BitVec.ofNat 64 i) = true)
    (bound : offset.toNat < 309) :
    FragmentV1Machine.AccessAllowed target ⟨true,pool+offset,1⟩ := by
  let region : Region := ⟨"$threshold",.constant,pool,309,1,false⟩
  have address : (pool+offset).toNat = pool.toNat+offset.toNat := by
    rw [BitVec.toNat_add,Nat.mod_eq_of_lt (by omega)]
  refine ⟨?_,region,?_,nowrap,?_,?_,?_⟩
  · change (pool+offset).toNat+1 ≤ 2^64
    rw [address]
    omega
  · rw [regions,SPromote.ShiftedRegions.split,pools]
    simp [region]
  · change pool.toNat ≤ (pool+offset).toNat
    rw [address]
    omega
  · change (pool+offset).toNat+1 ≤ pool.toNat+309
    rw [address]
    omega
  · change ∀ i, i < 1 → target.initialized (pool+offset+BitVec.ofNat 64 i) = true
    intro i one
    have zero : i = 0 := by omega
    subst i
    simpa [BitVec.ofNat_toNat] using initialized offset.toNat bound

#print axioms byte
end SClean.PoolLoadSafety
