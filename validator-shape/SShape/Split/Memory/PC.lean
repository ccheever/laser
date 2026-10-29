import SShape.Split.Memory.Machine

-- @ref LLP 0002.003#34-producers — actual coordinate cancellation and relocation for the memory invariant.
namespace SShape.Split.Memory.PC
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem unique (base : Addr) (i j : Nat) (left : i ≤ 4419) (right : j ≤ 4419)
    (same : base+BitVec.ofNat 64 (4*i) = base+BitVec.ofNat 64 (4*j)) : i = j := by
  have cancel : BitVec.ofNat 64 (4*i) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat cancel
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega : 4*i < 2^64),
    Nat.mod_eq_of_lt (by omega : 4*j < 2^64)] at numeric
  omega

theorem host_outside (run : Run) (index : Nat) (bound : index ≤ 4419) :
    run.target.machine.x 30 ≠ run.a.imageBase+BitVec.ofNat 64 (4*index) := by
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  intro same
  apply run.entry.returnOutside
  change run.a.imageBase.toNat ≤ (run.target.machine.x 30).toNat ∧
    (run.target.machine.x 30).toNat < run.a.imageBase.toNat+4*shapedImage.words.length
  rw [same,Lower.add_toNat run.a.imageBase (4*index) (by omega),DecodeFacts.word_count]
  omega

theorem offset_coordinate (base : Addr) (i j : Nat) (bound : j < 4419) (offset : Addr)
    (same : (base+BitVec.ofNat 64 (4*i))+offset = base+BitVec.ofNat 64 (4*j)) :
    (BitVec.ofNat 64 (4*i)+offset).toNat = 4*j := by
  have cancel : BitVec.ofNat 64 (4*i)+offset = BitVec.ofNat 64 (4*j) := by bv_omega
  rw [cancel,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]

theorem relative (base : Addr) (i j : Nat) (bound : j < 4419) (offset : Addr)
    (same : (base+BitVec.ofNat 64 (4*i))+offset = base+BitVec.ofNat 64 (4*j)) :
    (base+BitVec.ofNat 64 (4*Certificate.point i))+Certificate.displacement i offset =
      base+BitVec.ofNat 64 (4*Certificate.point j) := by
  have coordinate := offset_coordinate base i j bound offset same
  rw [Sound.relative,coordinate]
  simp only [Certificate.bytePoint,show 4*j < 17676 by omega,↓reduceIte,
    show 4*j/4 = j by omega,show 4*j%4 = 0 by omega,Nat.add_zero]


end SShape.Split.Memory.PC
