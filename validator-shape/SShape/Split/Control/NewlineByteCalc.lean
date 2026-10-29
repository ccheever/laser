import SShape.Split.Control.NewlineCode

/-! [inferred] These calculations retain the descriptor load and the byte
load. Memory is abstract; byte equality is a separate actual-prefix obligation.
-- @ref LLP 0002.003#34-producers — interpret guarded newline memory and control.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem byte_source_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt byteSource) base (List.range 8) state ∧
      (calculate byteSource.toList state).pc = if newlineByte state = 10 then base+44 else base+32 := by
  change machineFollows (codeAt byteSource) base [0,1,2,3,4,5,6,7] state ∧ _
  by_cases byte : newlineByte state = 10
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals simp +decide [newlineByte,descriptor] at byte
  all_goals simp +decide [newlineByte,descriptor,byte,codeAt,byteSource,calculate,machineFollows,pc,
    Arm64.execMemory,Arm64.execAdd,Arm64.execMoveWide,Arm64.execLogical,Arm64.address,Arm64.writeback,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Size.bytes,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.extend,Arm64.condition,BitVec.add_assoc]
  all_goals bv_omega

 theorem byte_target_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt byteTarget) base (List.range 4) state ∧
      (calculate byteTarget.toList state).pc = if newlineByte state = 10 then base+24 else base+16 := by
  change machineFollows (codeAt byteTarget) base [0,1,2,3] state ∧ _
  by_cases byte : newlineByte state = 10
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals simp +decide [newlineByte,descriptor] at byte
  all_goals simp +decide [newlineByte,descriptor,byte,codeAt,byteTarget,calculate,machineFollows,pc,
    Arm64.execMemory,Arm64.execAdd,Arm64.address,Arm64.writeback,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Size.bytes,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.extend,Arm64.condition,BitVec.add_assoc]
  all_goals bv_omega

end SShape.Split.Control
