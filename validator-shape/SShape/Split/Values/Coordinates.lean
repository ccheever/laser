import SShape.Split.Values.Machine

/-!
[inferred] Source code coordinates are injective on the bounded image. The
host link is outside the full shared image, including the original pool.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport saved return origins through actual source coordinates.
-/
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.point

theorem coordinate_injective (base : Addr) (i j : Nat) (left : i ≤ 4419) (right : j ≤ 4419)
    (equal : base+BitVec.ofNat 64 (4*i) = base+BitVec.ofNat 64 (4*j)) : i = j := by
  have bits : BitVec.ofNat 64 (4*i) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat bits
  rw [BitVec.toNat_ofNat,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)] at numeric
  omega

theorem host_outside (run : SShape.Run) (index : Nat) (bound : index ≤ 4419) :
    run.a.imageBase+BitVec.ofNat 64 (4*index) ≠ run.target.machine.x 30 := by
  have outside := run.entry.returnOutside
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have numeric := Lower.add_toNat run.a.imageBase (4*index) (by omega)
  intro equal
  apply outside
  change run.a.imageBase.toNat ≤ (run.target.machine.x 30).toNat ∧
    (run.target.machine.x 30).toNat < run.a.imageBase.toNat+4*shapedImage.words.length
  rw [←equal,numeric,DecodeFacts.word_count]
  omega

theorem tagged_coordinate (run : SShape.Run) (left right : Addr) (index : Nat) (bound : index < 4419)
    (tagged : Links.Tagged run.a.imageBase (run.target.machine.x 30) left right)
    (coordinate : left = run.a.imageBase+BitVec.ofNat 64 (4*index)) :
    right = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point index) := by
  obtain ⟨tag,tagBound,leftEq,rightEq⟩ := tagged
  by_cases root : tag = 0
  · subst tag
    have host : left = run.target.machine.x 30 := leftEq
    exact False.elim (host_outside run index (Nat.le_of_lt bound) (coordinate.symm.trans host))
  · simp only [Links.sourceOrigin,STune.Split.Values.Links.sourceOrigin,root,↓reduceIte] at leftEq
    have equal := coordinate_injective run.a.imageBase tag index tagBound (Nat.le_of_lt bound)
      (leftEq.symm.trans coordinate)
    subst tag
    simpa only [Links.targetOrigin,root,↓reduceIte] using rightEq

theorem tagged_host (run : SShape.Run) (left right : Addr)
    (tagged : Links.Tagged run.a.imageBase (run.target.machine.x 30) left right)
    (host : left = run.target.machine.x 30) : right = run.target.machine.x 30 := by
  obtain ⟨tag,bound,leftEq,rightEq⟩ := tagged
  by_cases root : tag = 0
  · subst tag
    exact rightEq
  · simp only [Links.sourceOrigin,STune.Split.Values.Links.sourceOrigin,root,↓reduceIte] at leftEq
    exact False.elim (host_outside run tag bound (leftEq.symm.trans host))

#print axioms tagged_coordinate
#print axioms tagged_host
end SShape.Split.Values
