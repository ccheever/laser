import SClean.PoolValues

/-!
[inferred] A named-pool extent supplies the missing offset bound. Combined
with the checked symbolic address shape, it justifies an actual relocated
one-byte read. The bounds premise is explicit and is not inferred from a
passing pool-address Boolean.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — separate checked pointer arithmetic from actual read permission.
-/
namespace SClean.PoolRead
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem offset_bound (base offset : Addr)
    (inside : base.toNat ≤ (base+offset).toNat ∧ (base+offset).toNat < base.toNat+309) : offset.toNat < 309 := by
  have offsetSmall := offset.isLt
  have baseSmall := base.isLt
  simp only [BitVec.toNat_add] at inside
  omega

theorem byte (environment : Environment) (sourcePool targetPool : Addr) (left right : Term) (source target : Mem)
    (bases : PoolValues.Bases environment sourcePool targetPool) (checked : Symbolic.poolAddress left right = true)
    (inside : sourcePool.toNat ≤ (left.eval environment).toNat ∧ (left.eval environment).toNat < sourcePool.toNat+309)
    (bytes : ∀ i, i < 309 → source (sourcePool+BitVec.ofNat 64 i) = target (targetPool+BitVec.ofNat 64 i)) :
    source (left.eval environment) = target (right.eval environment) := by
  obtain ⟨offset,leftEq,rightEq⟩ := PoolValues.address environment sourcePool targetPool left right bases checked
  rw [leftEq] at inside
  have bound := offset_bound sourcePool offset inside
  have equal := bytes offset.toNat bound
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,←leftEq,←rightEq] using equal

#print axioms offset_bound
#print axioms byte
end SClean.PoolRead
