import SShape.Split.Control.NewlineCode

/-! [inferred] Both guard paths retain the real unsigned bound test.
-- @ref LLP 0002.003#34-producers — interpret the shortened newline guard on actual states.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem guard_source_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt newlineSource) base (guardPath state) state ∧
      (calculate ((guardPath state).map (codeAt newlineSource)) state).pc = if guardExit state then base+60 else base+16 := by
  by_cases compared : state.x 9 ≤ state.x 13
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals simp [guardPath,guardExit,compared,codeAt,newlineSource,calculate,machineFollows,pc,
    Arm64.execAdd,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc]
  all_goals bv_omega

 theorem guard_target_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt guardTarget) base [0,1] state ∧
      (calculate guardTarget.toList state).pc = if guardExit state then base+32 else base+8 := by
  by_cases compared : state.x 9 ≤ state.x 13
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals simp [guardExit,compared,codeAt,guardTarget,calculate,machineFollows,pc,
    Arm64.execAdd,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc]
  all_goals bv_omega

end SShape.Split.Control
