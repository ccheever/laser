import SDscan.Split.Line.Code

/-! [inferred] Equations for the exact line block, on arbitrary machine
states. The vector comparison aliases its source and destination.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — execute the decoded words before reasoning about the scan.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def address (state : Arm64.State) : Addr := state.x 1+state.x 13

def gathered (state : Arm64.State) : Arm64.State :=
  { (state.writeX 8 (address state)).writeV 0
      ((mask state.mem (address state)).setWidth 128) |>.writeX 0 (mask state.mem (address state)) with
    pc := state.pc+20 }

theorem gather_result (state : Arm64.State) (constant : state.v 1 = Showcase.splat 10) :
    calculate gather state = gathered state := by
  simp only [gather,calculate,instruction,gapCode]
  simp [Lower.movi_value,Lower.compare_value,Lower.shrn_value,Arm64.execAdd,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.State.read,
    Arm64.State.readX,Arm64.State.readV,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.writeV,Arm64.Width.bits,Arm64.operand,Arm64.shift,Lower.add_value,
    mask,gathered,address,constant,Arm64.lane,BitVec.add_assoc]
  constructor
  · funext i
    simp only [BitVec.extractLsb'_setWidth_of_le (show 0+64 ≤ 128 by decide),BitVec.extractLsb'_eq_self]
  · funext i
    split <;> simp_all

theorem miss_result (state : Arm64.State) (constant : state.v 1 = Showcase.splat 10)
    (empty : mask state.mem (address state) = 0) :
    calculate miss state = { (gathered state).writeX 13 (state.x 13+16) true with pc := state.pc } := by
  simp only [address] at empty
  rw [miss,calculate_append,gather_result state constant]
  simp +decide [calculate,instruction,gapCode,gathered,address,empty,Arm64.State.read,Arm64.State.readX,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.writeV,Arm64.Width.bits,Arm64.execAdd,
    Arm64.operand,Lower.add_value,BitVec.add_assoc]

def distance (state : Arm64.State) : Addr := (mask state.mem (address state)).reverse.clz >>> 2
def destination (state : Arm64.State) : Addr :=
  if state.x 13+distance state < state.x 9 then state.x 13+distance state else state.x 9

theorem hit_cursor (state : Arm64.State) (constant : state.v 1 = Showcase.splat 10)
    (nonzero : mask state.mem (address state) ≠ 0) :
    (calculate hit state).x 13 = destination state := by
  simp only [address] at nonzero
  rw [hit,calculate_append,gather_result state constant]
  simp +decide [calculate,instruction,gapCode,gathered,address,destination,distance,nonzero,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.State.writeV,
    Arm64.Width.bits,Arm64.execBit,Arm64.execAdd,Arm64.operand,Arm64.shift,
    Lower.add_value,BitVec.add_assoc]
  split <;> split <;> simp_all [BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def] <;> omega

theorem hit_pc (state : Arm64.State) (constant : state.v 1 = Showcase.splat 10)
    (nonzero : mask state.mem (address state) ≠ 0) :
    (calculate hit state).pc = state.pc-17112 := by
  simp only [address] at nonzero
  rw [hit,calculate_append,gather_result state constant]
  simp +decide [calculate,instruction,gapCode,gathered,address,nonzero,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.execBit,Arm64.execAdd,Arm64.operand,Arm64.shift,
    Lower.add_value,BitVec.add_assoc]
  split <;> simp_all [address] <;> bv_omega

#print axioms gather_result
#print axioms hit_cursor
end SDscan.Split.Line
