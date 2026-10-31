import SDscan.Split.Line.Scan

/-! [inferred] The predecessor's root loop is interpreted on arbitrary raw
states. No target property is used to specify the scalar boundary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compare the vector path with the actual scalar LF loop.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def scalarMiss : List Instr := sourceCode.toList
def scalarHit : List Instr := (sourceCode.toList).take 6
def scalarEnd : List Instr := (sourceCode.toList).take 2
def descriptor (state : Arm64.State) : Addr := state.mem.readLE (state.x 6+19616) 8
def scalarByte (state : Arm64.State) : Byte := state.mem (descriptor state+state.x 13)

theorem read_one (memory : Mem) (address : Addr) : memory.readLE address 1 = memory address := by
  simpa using Showcase.readLE_byte memory address 1 0 (by decide)

theorem scalar_end (state : Arm64.State) (outside : state.x 9 ≤ state.x 13) :
    (calculate scalarEnd state).pc = state.pc+32 ∧
    (calculate scalarEnd state).x = state.x ∧ (calculate scalarEnd state).mem = state.mem := by
  simp +decide [scalarEnd,sourceCode,calculate,Arm64.execAdd,Arm64.State.read,
    Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
    Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc]
  simp_all [BitVec.le_def,BitVec.ule_eq_decide]

theorem scalar_miss (state : Arm64.State) (inside : state.x 13 < state.x 9)
    (absent : scalarByte state ≠ 10) :
    (calculate scalarMiss state).pc = state.pc ∧
    (calculate scalarMiss state).x 13 = state.x 13+1 ∧
    (calculate scalarMiss state).mem = state.mem ∧
    (calculate scalarMiss state).x 9 = state.x 9 ∧
    (calculate scalarMiss state).x 6 = state.x 6 := by
  simp only [scalarByte,descriptor] at absent
  simp +decide [scalarMiss,sourceCode,calculate,Arm64.execAdd,Arm64.State.read,
    Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
    Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,Arm64.extend,read_one,Lower.add_value]
  simp_all [BitVec.le_def,BitVec.lt_def,BitVec.ule_eq_decide]
  repeat' split
  all_goals bv_omega

theorem scalar_hit (state : Arm64.State) (inside : state.x 13 < state.x 9)
    (found : scalarByte state = 10) :
    (calculate scalarHit state).pc = state.pc+32 ∧
    (calculate scalarHit state).x 13 = state.x 13 ∧
    (calculate scalarHit state).mem = state.mem := by
  simp only [scalarByte,descriptor] at found
  simp +decide [scalarHit,sourceCode,calculate,Arm64.execAdd,Arm64.State.read,
    Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
    Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,Arm64.extend,read_one,Lower.add_value]
  simp_all [BitVec.le_def,BitVec.lt_def,BitVec.ule_eq_decide]
  repeat' split
  all_goals bv_omega

#print axioms scalar_hit
end SDscan.Split.Line
