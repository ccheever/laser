import SShape.Split.Control.MacroPaths

-- @ref LLP 0002.003#34-producers — actual complete pure CFG replay on arbitrary 64-bit inputs.
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

 theorem pure2_source_value (state : Arm64.State) :
    (calculate ((wordPath (state.x 12)).map (codeAt pureSource2)) state).x 0 = wordValue (state.x 12) := by
  by_cases h65 : 65 ≤ state.x 12
  all_goals by_cases h90 : state.x 12 ≤ 90
  all_goals by_cases h97 : 97 ≤ state.x 12
  all_goals by_cases h122 : state.x 12 ≤ 122
  all_goals by_cases h48 : 48 ≤ state.x 12
  all_goals by_cases h57 : state.x 12 ≤ 57
  all_goals by_cases h95 : state.x 12 = 95
  all_goals first | (exfalso; bv_omega) | skip
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals
    simp [wordPath,wordValue,alphabetic,uppercase,lowercase,numeric,h65,h90,h97,h122,h48,h57,h95,codeAt,pureSource2,calculate,
      Arm64.execAdd,Arm64.execMoveWide,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition]
  all_goals repeat' split
  all_goals bv_omega

 theorem pure2_source_follow (state : Arm64.State) (base : Addr) (pc : state.pc = base) :
    machineFollows (codeAt pureSource2) base (wordPath (state.x 12)) state ∧
      (calculate ((wordPath (state.x 12)).map (codeAt pureSource2)) state).pc = base+92 := by
  by_cases h65 : 65 ≤ state.x 12
  all_goals by_cases h90 : state.x 12 ≤ 90
  all_goals by_cases h97 : 97 ≤ state.x 12
  all_goals by_cases h122 : state.x 12 ≤ 122
  all_goals by_cases h48 : 48 ≤ state.x 12
  all_goals by_cases h57 : state.x 12 ≤ 57
  all_goals by_cases h95 : state.x 12 = 95
  all_goals first | (exfalso; bv_omega) | skip
  all_goals simp only [BitVec.ofNat_eq_ofNat] at *
  all_goals
    simp [wordPath,wordValue,alphabetic,uppercase,lowercase,numeric,h65,h90,h97,h122,h48,h57,h95,codeAt,pureSource2,calculate,
      Arm64.execAdd,Arm64.execMoveWide,Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.condition,machineFollows,pc,BitVec.add_assoc]
  all_goals repeat' split
  all_goals bv_omega

end SShape.Split.Control
