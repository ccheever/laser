import SShape.Checks

/-! [inferred] The complete finite certificate has a total lookup interface.
No simulation theorem is inferred from checker success.
-- @ref LLP 0002.003#34-producers — expose checked literal facts to independent row proofs.
-/
namespace SShape.Sound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
attribute [local irreducible] proposal

theorem checked (index : Nat) (bound : index < 4419) : Checker.check index = true := by
  have group : index/64 ∈ List.range 70 := List.mem_range.mpr (by omega)
  have all := List.all_eq_true.mp Checks.chunks (index/64) group
  have offset : index%64 ∈ List.range (min 64 (4419-64*(index/64))) := List.mem_range.mpr (by omega)
  have found := List.all_eq_true.mp all (index%64) offset
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using found

theorem step (index : Nat) (bound : index < 4419) :
    point (index+1) = point index+(if (row index).width then 1 else 0) := by
  have all := checked index bound
  simp only [Checker.check,Bool.and_eq_true,decide_eq_true_eq] at all
  omega

theorem relative (base : Addr) (index : Nat) (offset : Addr) :
    (base+BitVec.ofNat 64 (4*point index))+displacement index offset =
      base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) := by
  unfold displacement
  bv_omega

#print axioms checked
end SShape.Sound
