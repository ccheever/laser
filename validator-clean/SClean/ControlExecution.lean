import SClean.PositionSound
import SClean.ValueInterpretation

/-!
[inferred] Conditional control and link addresses follow the shrinking map.
Zero target steps preserve the mapped PC only for a checked non-taken source
branch; retained instructions advance by one target word.
-- @ref LLP 0002.003#34-producers — handle stuttering PCs and saved link values explicitly.
-/
namespace SClean.ControlExecution
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem sequential (base : Addr) (index : Nat) (bound : index < 8985) (retained : Position.kept index = true) :
    (base+BitVec.ofNat 64 (4*Position.point index))+4 = base+BitVec.ofNat 64 (4*Position.point (index+1)) := by
  rw [PositionSound.step index bound,retained]
  simp only [↓reduceIte,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem deleted (base : Addr) (index : Nat) (bound : index < 8985) (removed : Position.kept index = false) :
    base+BitVec.ofNat 64 (4*Position.point index) = base+BitVec.ofNat 64 (4*Position.point (index+1)) := by
  rw [PositionSound.step index bound,removed]
  simp

theorem relative (base : Addr) (index next : Nat) (offset : Addr)
    (nextBound : next < 8985) (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    (base+BitVec.ofNat 64 (4*Position.point index))+Position.displacement index offset =
      base+BitVec.ofNat 64 (4*Position.point next) := by
  rw [Position.relative,destination]
  unfold Position.bytePoint
  rw [if_pos (by omega)]
  simp

def origin (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*tag)

def targetOrigin (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*Position.point tag)

theorem source_link (base host : Addr) (state : Arm64.State) (index : Nat)
    (pc : state.pc = base+BitVec.ofNat 64 (4*index)) : state.pc+4 = origin base host (index+1) := by
  simp only [origin,show index+1 ≠ 0 by omega,↓reduceIte,pc,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem target_link (base host : Addr) (state : Arm64.State) (index : Nat)
    (bound : index < 8985) (retained : Position.kept index = true)
    (pc : state.pc = base+BitVec.ofNat 64 (4*Position.point index)) : state.pc+4 = targetOrigin base host (index+1) := by
  unfold targetOrigin
  rw [if_neg (by omega),pc]
  exact sequential base index bound retained

theorem compare_not_taken (state : Arm64.State) (width : Arm64.Width) (nonzero : Bool) (r : Fin 31) (offset : Addr)
    (value : Addr) (read : state.x r = value)
    (untaken : ((value.setWidth width.bits != 0) == nonzero) = false) :
    Arm64.exec (.compareBranch width nonzero (Recipe.reg r) offset) state = {state with pc := state.pc+4} := by
  change {state with pc := if ((state.read width (Recipe.reg r) != 0) == nonzero) then state.pc+offset else state.pc+4} = _
  simp only [Arm64.State.read,Recipe.read_reg,read,untaken,Bool.false_eq_true,↓reduceIte]

theorem compare_taken (state : Arm64.State) (width : Arm64.Width) (nonzero : Bool) (r : Fin 31) (offset : Addr)
    (value : Addr) (read : state.x r = value)
    (taken : ((value.setWidth width.bits != 0) == nonzero) = true) :
    Arm64.exec (.compareBranch width nonzero (Recipe.reg r) offset) state = {state with pc := state.pc+offset} := by
  change {state with pc := if ((state.read width (Recipe.reg r) != 0) == nonzero) then state.pc+offset else state.pc+4} = _
  simp only [Arm64.State.read,Recipe.read_reg,read,taken,↓reduceIte]

#print axioms sequential
#print axioms relative
#print axioms target_link
#print axioms compare_not_taken
end SClean.ControlExecution
