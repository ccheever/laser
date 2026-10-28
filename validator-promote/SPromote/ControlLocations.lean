import SPromote.ControlFrame

/-!
[inferred] Branch destinations inside the source code prefix map to the
corresponding promoted point. Code/pool relocation remains arithmetic on the
actual 64-bit PCs; no block reordering is introduced.
-- @ref LLP 0002.003#118-s4-the-route — preserve executable code destinations with inserted spill words.
-/
namespace SPromote.ControlLocations
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem code_point (index : Nat) (bound : index < 8967) :
    TargetCheck.bytePoint (BitVec.ofNat 64 (4*index)).toNat = 4*Target.point index := by
  have small : 4*index < 2^64 := by omega
  have value : (BitVec.ofNat 64 (4*index)).toNat = 4*index := by
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
  rw [value]
  unfold TargetCheck.bytePoint
  rw [if_pos (by omega)]
  have divided : 4*index/4 = index := by omega
  have remainder : (4*index)%4 = 0 := by omega
  rw [divided,remainder,Nat.add_zero]

theorem source_branch (source : Arm64.State) (code : Addr) (index next : Nat) (offset : Addr)
    (pc : source.pc = (code+72)+BitVec.ofNat 64 (4*index))
    (destination : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next)) :
    (Arm64.exec (.branch true offset) source).pc = (code+72)+BitVec.ofNat 64 (4*next) := by
  change source.pc+offset = _
  rw [pc,BitVec.add_assoc,destination]

theorem target_branch (target : Arm64.State) (code : Addr) (index current next : Nat) (offset : Addr)
    (pc : target.pc = code+BitVec.ofNat 64 (4*current))
    (destination : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next)) (bound : next < 8967) :
    (Arm64.exec (.branch true (TargetCheck.relocatedOffset index current offset)) target).pc =
      code+BitVec.ofNat 64 (4*Target.point next) := by
  change target.pc+TargetCheck.relocatedOffset index current offset = _
  rw [pc,Control.relative_target,destination,code_point next bound]

#print axioms code_point
end SPromote.ControlLocations
