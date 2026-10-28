import SPromote.TargetCheck
import Validator.Lower.FragmentV1.Registers

/-!
[inferred] Relative branch relocation and the single pool ADR use the actual
executable PC arithmetic. Source and target image bases differ by the eighteen
added words so canonical pool pointers can remain ordinary equal data values.
-- @ref LLP 0002.003#118-s4-the-route — preserve branch destinations and canonical pool addresses without layout changes.
-/
namespace SPromote.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Target TargetCheck

theorem relative_target (base : Addr) (index next : Nat) (offset : Addr) :
    (base+BitVec.ofNat 64 (4*next))+relocatedOffset index next offset =
      base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) := by
  unfold relocatedOffset
  let value := BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)
  change (base+BitVec.ofNat 64 (4*next))+(value-BitVec.ofNat 64 (4*next)) = base+value
  calc
    _ = (value-BitVec.ofNat 64 (4*next)+BitVec.ofNat 64 (4*next))+base := by ac_rfl
    _ = base+value := by rw [BitVec.sub_add_cancel,BitVec.add_comm]

theorem branch (state : Arm64.State) (base : Addr) (index next : Nat) (offset : Addr)
    (link : Bool) (atPC : state.pc = base+BitVec.ofNat 64 (4*next)) :
    (Arm64.exec (relocated index next (.branch link offset)) state).pc =
      base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) := by
  cases link <;> simpa only [relocated,Arm64.exec,atPC] using relative_target base index next offset

theorem compare_branch (source target : Arm64.State) (base : Addr)
    (index next : Nat) (width : Arm64.Width) (nonzero : Bool) (register : Arm64.Reg) (offset : Addr)
    (read : source.read width register = target.read width register)
    (atPC : target.pc = base+BitVec.ofNat 64 (4*next)) :
    (Arm64.exec (relocated index next (.compareBranch width nonzero register offset)) target).pc =
      if (source.read width register != 0) == nonzero then
        base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)
      else base+BitVec.ofNat 64 (4*(next+1)) := by
  simp only [relocated,Arm64.exec,← read,atPC]
  split
  · exact relative_target base index next offset
  · simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]

theorem conditional_branch (source target : Arm64.State) (base : Addr)
    (index next : Nat) (condition : BitVec 4) (offset : Addr)
    (flags : source.flags = target.flags)
    (atPC : target.pc = base+BitVec.ofNat 64 (4*next)) :
    (Arm64.exec (relocated index next (.branchCond condition offset)) target).pc =
      if Arm64.condition source.flags condition then
        base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)
      else base+BitVec.ofNat 64 (4*(next+1)) := by
  simp only [relocated,Arm64.exec,← flags,atPC]
  split
  · exact relative_target base index next offset
  · simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]

theorem adr_pool (source target : Arm64.State) (sourceBase targetBase : Addr)
    (index next : Nat) (destination : Fin 31) (offset : Addr)
    (bases : sourceBase = targetBase+72)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*next))
    (pool : 4*8967 ≤ (BitVec.ofNat 64 (4*index)+offset).toNat) :
    (Arm64.exec (.adr false (Recipe.reg destination) offset) source).x destination =
      (Arm64.exec (relocated index next (.adr false (Recipe.reg destination) offset)) target).x destination := by
  change (source.writeX (Recipe.reg destination) (source.pc+offset)).x destination =
    (target.writeX (Recipe.reg destination) (target.pc+relocatedOffset index next offset)).x destination
  rw [Recipe.write_reg_same,Recipe.write_reg_same,targetPC,relative_target]
  simp only [bytePoint,show ¬(BitVec.ofNat 64 (4*index)+offset).toNat < 4*8967 by omega,↓reduceIte,
    BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,sourcePC,bases]
  change ((targetBase+(72 : Addr))+BitVec.ofNat 64 (4*index))+offset =
    targetBase+((BitVec.ofNat 64 (4*index)+offset)+(72 : Addr))
  calc
    _ = targetBase+((72 : Addr)+(BitVec.ofNat 64 (4*index)+offset)) := by
      rw [BitVec.add_assoc,BitVec.add_assoc]
    _ = _ := by rw [BitVec.add_comm (72 : Addr)]

#print axioms branch
#print axioms adr_pool
end SPromote.Control
