import SShape.Split.Control.MacroPaths

/-! [inferred] Interpret the first complete source CFG on arbitrary register
inputs, then compare its live result with the actual arithmetic replacement.
-- @ref LLP 0002.003#34-producers — connect pure CFG arithmetic to actual ISA states.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem pure0_source_value (state : Arm64.State) :
    (calculate ((initialPath (state.x 12)).map (codeAt pureSource0)) state).x 0 = initialValue (state.x 12) := by
  by_cases h65 : 65 ≤ state.x 12
  all_goals by_cases h90 : state.x 12 ≤ 90
  all_goals by_cases h97 : 97 ≤ state.x 12
  all_goals by_cases h122 : state.x 12 ≤ 122
  all_goals by_cases h95 : state.x 12 = 95
  all_goals first | (exfalso; bv_omega) | skip
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals
    simp [initialPath,initialValue,alphabetic,uppercase,lowercase,h65,h90,h97,h122,h95,codeAt,pureSource0,calculate,
      Arm64.execAdd,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  all_goals repeat' split
  all_goals bv_omega

 theorem pure0_source_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt pureSource0) base (initialPath (state.x 12)) state ∧
      (calculate ((initialPath (state.x 12)).map (codeAt pureSource0)) state).pc = base+56 := by
  by_cases h65 : 65 ≤ state.x 12
  all_goals by_cases h90 : state.x 12 ≤ 90
  all_goals by_cases h97 : 97 ≤ state.x 12
  all_goals by_cases h122 : state.x 12 ≤ 122
  all_goals by_cases h95 : state.x 12 = 95
  all_goals first | (exfalso; bv_omega) | skip
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals
    simp [initialPath,initialValue,alphabetic,uppercase,lowercase,h65,h90,h97,h122,h95,codeAt,pureSource0,calculate,
      Arm64.execAdd,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,machineFollows,pc,BitVec.add_assoc]
  all_goals repeat' split
  all_goals bv_omega


end SShape.Split.Control
