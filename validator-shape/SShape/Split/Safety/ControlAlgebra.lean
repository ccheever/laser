import SShape.Split.Safety.Normal

-- @ref LLP 0002.003#34-producers — relate actual PCs and return payloads by cancellation and the checked byte map.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem coordinate_unique (base : Addr) (i j : Nat) (left : i < 4420) (right : j < 4420)
    (equal : base+BitVec.ofNat 64 (4*i) = base+BitVec.ofNat 64 (4*j)) : i = j := by
  have bits : BitVec.ofNat 64 (4*i) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat bits
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*i < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*j < 2^64 by omega)] at numeric
  omega

theorem relative_index (base : Addr) (i j : Nat) (right : j < 4419) (off : Addr)
    (equal : (base+BitVec.ofNat 64 (4*i))+off = base+BitVec.ofNat 64 (4*j)) :
    (BitVec.ofNat 64 (4*i)+off).toNat = 4*j := by
  have bits : BitVec.ofNat 64 (4*i)+off = BitVec.ofNat 64 (4*j) := by bv_omega
  rw [bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]

theorem relocated_pc (base : Addr) (i j : Nat) (bound : j < 4419) (off : Addr)
    (equal : (base+BitVec.ofNat 64 (4*i))+off = base+BitVec.ofNat 64 (4*j)) :
    (base+BitVec.ofNat 64 (4*Certificate.point i))+Certificate.displacement i off =
      base+BitVec.ofNat 64 (4*Certificate.point j) := by
  rw [Sound.relative,relative_index base i j bound off equal]
  unfold Certificate.bytePoint
  rw [if_pos (by omega)]
  have div : 4*j/4 = j := by omega
  have mod : 4*j%4 = 0 := by omega
  rw [div,mod,Nat.add_zero]

theorem sequential_index (base : Addr) (i j : Nat) (left : i < 4419) (right : j < 4419)
    (equal : (base+BitVec.ofNat 64 (4*i))+4 = base+BitVec.ofNat 64 (4*j)) : j = i+1 := by
  have next : (base+BitVec.ofNat 64 (4*i))+4 = base+BitVec.ofNat 64 (4*(i+1)) := by
    bv_omega
  rw [next] at equal
  exact (coordinate_unique base (i+1) j (by omega) (by omega) equal).symm

theorem normal_sequential_pc (base : Addr) (i j : Nat) (left : i < 4419) (right : j < 4419)
    (normal : Normal i)
    (equal : (base+BitVec.ofNat 64 (4*i))+4 = base+BitVec.ofNat 64 (4*j)) :
    (base+BitVec.ofNat 64 (4*Certificate.point i))+4 = base+BitVec.ofNat 64 (4*Certificate.point j) := by
  have index := sequential_index base i j left right equal
  rw [index,(normal_recipe i left normal).2.2.1]
  bv_omega

theorem adr_data (i : Nat) (bound : i < 4419) (rd : Reg) (off : Addr)
    (actual : Certificate.source i = .adr false rd off) :
    17676 ≤ (BitVec.ofNat 64 (4*i)+off).toNat := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  rw [actual] at checked
  exact of_decide_eq_true checked.2

theorem adr_value (base : Addr) (i : Nat) (bound : i < 4419) (rd : Reg) (off : Addr)
    (actual : Certificate.source i = .adr false rd off) :
    (base+BitVec.ofNat 64 (4*Certificate.point i))+Certificate.displacement i off =
      (base+BitVec.ofNat 64 (4*i))+off := by
  rw [Sound.relative]
  unfold Certificate.bytePoint
  rw [if_neg (by have := adr_data i bound rd off actual; omega)]
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  bv_omega

end SShape.Split.Safety
