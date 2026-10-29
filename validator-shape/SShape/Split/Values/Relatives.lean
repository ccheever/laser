import SShape.Split.Values.LocalFacts

-- @ref LLP 0002.003#34-producers — transport actual scalar branch and ADR coordinates through the checked map.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] Certificate.point Certificate.proposal

theorem byte_point (index : Nat) (bound : index < 4419) :
    Certificate.bytePoint (BitVec.ofNat 64 (4*index)).toNat = 4*Certificate.point index := by
  rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  unfold Certificate.bytePoint
  rw [if_pos (by omega)]
  simp [Nat.mul_div_cancel_left,Nat.mul_mod_right]

theorem relocated_coordinate (base : Addr) (index next : Nat) (offset : Addr)
    (bound : next < 4419)
    (old : (base+BitVec.ofNat 64 (4*index))+offset = base+BitVec.ofNat 64 (4*next)) :
    (base+BitVec.ofNat 64 (4*Certificate.point index))+Certificate.displacement index offset =
      base+BitVec.ofNat 64 (4*Certificate.point next) := by
  have relative : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next) := by bv_omega
  rw [Sound.relative,relative,byte_point next bound]

theorem sequential_coordinate (base : Addr) (index next : Nat) (bound : index < 4419)
    (nextBound : next < 4419) (kept : (Certificate.row index).width = true)
    (old : (base+BitVec.ofNat 64 (4*index))+4 = base+BitVec.ofNat 64 (4*next)) :
    (base+BitVec.ofNat 64 (4*Certificate.point index))+4 = base+BitVec.ofNat 64 (4*Certificate.point next) := by
  have oldNext : (base+BitVec.ofNat 64 (4*index))+4 = base+BitVec.ofNat 64 (4*(index+1)) := by
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  have same := coordinate_injective base next (index+1) (by omega) (by omega) (old.symm.trans oldNext)
  subst next
  exact Links.sequential base index bound kept

end SShape.Split.Values
